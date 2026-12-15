//! Exercise the design v2 API on synthetic content, with real renders and editable exports.
use deckcraft_engine::Session;
use serde_json::json;
use std::{error::Error, fs, path::PathBuf, sync::Arc, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::args().nth(1).ok_or("Pass an output directory")?);
    fs::create_dir_all(&out)?;
    let mut s = Session::with_new();
    s.execute("design.applyRecipe",&json!({"recipeId":"vs.two-column","themeId":"vs.clean","slotValues":{"title":"Đối chiếu cách tổ chức","leftTitle":"Hiện tại","left":"Ghi phiếu thủ công\nTra cứu ở nhiều sổ\nKhó kiểm tra hạn trả","rightTitle":"Đề xuất","right":"Gom thông tin chính\nTìm sách theo từ khóa\nHiển thị ngày cần trả","footer":"Nội dung giả lập để kiểm tra thiết kế"}}))?;
    let context = s.execute("ai.designContext", &json!({"scope":"slide"}))?;
    let page = context["slides"][0]["id"].clone();
    let before = s.doc()?.doc.clone();
    let input = json!({"contextId":context["contextId"],"plan":{"version":2,"summary":"So sánh hai phương án và tách luồng triển khai","operations":[
        {"kind":"compose_slide","slideId":page,"recipeId":"vs.compare","recipeVersion":1,"themeId":"vs.editorial","slotValues":{"title":"Hai phương án tổ chức","eyebrow":"ĐỐI CHIẾU · NỘI DUNG GIẢ LẬP","leftTitle":"Hiện tại","left":"Ghi phiếu thủ công\nTra cứu ở nhiều sổ\nKhó kiểm tra hạn trả","rightTitle":"Đề xuất","right":"Gom thông tin chính\nTìm sách theo từ khóa\nHiển thị ngày cần trả","footer":"Nguyên văn giữ lại: Cần làm rõ bước tiếp theo."},"slotStyles":{"leftTitle":{"bold":true},"rightTitle":{"bold":true}}},
        {"kind":"compose_slide","append":true,"recipeId":"vs.flow","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Ba bước thử nghiệm","eyebrow":"KẾ HOẠCH · NỘI DUNG GIẢ LẬP","step1":"Chuẩn bị","step1Body":"Chọn dữ liệu và nội dung cần giữ.","step2":"Thực hiện","step2Body":"Dựng bản thử với một luồng đơn giản.","step3":"Đối chiếu","step3Body":"So sánh trên cùng bộ tình huống.","footer":"Chỉ dùng minh họa; chưa phải kết quả triển khai thực tế."},"notes":"Nhắc người nghe rằng đây là dữ liệu minh họa."}
    ]}});
    let draft = s.execute("ai.designPreview", &input)?;
    let mut renders = Vec::new();
    for (index, page) in draft["slideIds"].as_array().ok_or("No changed slides")?.iter().enumerate() {
        for stage in ["before", "after"] {
            let image = s.execute("ai.designRender", &json!({"draftId":draft["draftId"],"slideId":page,"stage":stage,"width":1280}))?;
            if image["exists"] == true {
                let bytes = deckcraft_engine::cmd::base64_decode(image["png"].as_str().ok_or("No PNG")?).ok_or("Bad PNG encoding")?;
                let name = format!("{}-{stage}.png", index + 1);
                fs::write(out.join(&name), bytes)?;
                renders.push(json!({"slideId":page,"stage":stage,"file":name,"width":image["width"],"height":image["height"]}));
            } else {
                renders.push(json!({"slideId":page,"stage":stage,"reason":image["reason"]}));
            }
        }
    }
    let check = s.execute("ai.designCheck", &json!({"draftId":draft["draftId"]}))?;
    let mut warm_ms = Vec::new();
    for _ in 0..15 {
        let start = Instant::now();
        s.execute("ai.designRender", &json!({"draftId":draft["draftId"],"slideId":draft["slideIds"][0],"stage":"after","width":1280}))?;
        warm_ms.push(start.elapsed().as_secs_f64() * 1000.);
    }
    let mut sorted = warm_ms.clone();
    sorted.sort_by(f64::total_cmp);
    let render_p95_ms = sorted[(sorted.len() as f64 * 0.95).ceil() as usize - 1];
    if !Arc::ptr_eq(&before, &s.doc()?.doc) {
        return Err("Preview/check changed the document".into());
    }
    s.execute("ai.designApply", &json!({"draftId":draft["draftId"]}))?;
    let after = s.doc()?.doc.clone();
    s.execute("edit.undo", &json!({}))?;
    if !Arc::ptr_eq(&before, &s.doc()?.doc) {
        return Err("Whole design did not undo in one step".into());
    }
    s.execute("edit.redo", &json!({}))?;
    if !Arc::ptr_eq(&after, &s.doc()?.doc) {
        return Err("Whole design did not redo".into());
    }
    let bytes = deckcraft_pptx::export(&after)?;
    let reopened = deckcraft_pptx::import(&bytes)?;
    if reopened.slides.len() != after.slides.len() {
        return Err("PPTX lost slides".into());
    }
    for (a, b) in after.slides.iter().zip(&reopened.slides) {
        let texts = |p: &deckcraft_model::Slide| p.shapes.iter().filter_map(|s| s.text.as_ref().map(|t| t.text())).collect::<Vec<_>>();
        if texts(a) != texts(b) || a.shapes.len() != b.shapes.len() {
            return Err("PPTX lost editable content".into());
        }
    }
    fs::write(out.join("editable-design-v2.pptx"), bytes)?;
    s.execute("file.export", &json!({"path":out.join("editable-design-v2.pdf").to_string_lossy(),"format":"pdf"}))?;
    fs::write(out.join("input.json"), serde_json::to_vec_pretty(&input)?)?;
    fs::write(out.join("context.json"), serde_json::to_vec_pretty(&context)?)?;
    fs::write(out.join("check.json"), serde_json::to_vec_pretty(&check)?)?;
    fs::write(
        out.join("result.json"),
        serde_json::to_vec_pretty(
            &json!({"draft":draft,"renders":renders,"benchmark":{"width":1280,"height":720,"warmMs":warm_ms,"p95Ms":render_p95_ms,"includes":"scope revalidation + CPU render + PNG/base64 encoding","scope":"one changed slide of a two-page fixture, not the final 10-page performance gate"},"previewIsolated":true,"applyUndoRedo":true,"editablePptxRoundTrip":true,"providerCalls":0,"mode":"Synthetic typed-plan fixture; not output from a real model"}),
        )?,
    )?;
    println!("Design v2 proof: {}", out.display());
    Ok(())
}
