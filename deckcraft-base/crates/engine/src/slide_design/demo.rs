//! Original non-user sample content for offline catalog thumbnails and render fixtures.
use super::{Composition, RECIPES, SlotValue, fail};
use crate::Result;
use std::collections::BTreeMap;

pub fn composition(recipe_id: &str, theme_id: &str) -> Result<Composition> {
    let recipe = RECIPES.iter().find(|r| r.id == recipe_id).ok_or_else(|| fail("Unknown demo recipe"))?;
    let mut slots = BTreeMap::new();
    for slot in recipe.slots.iter().filter(|s| s.kind == "text") {
        let text = match slot.key {
            "title" if recipe_id == "vs.cover" => "Ý tưởng lớn,\ntrình bày rõ",
            "title" => "Tổ chức công việc rõ ràng",
            "subtitle" => "Chọn nội dung chính và dẫn người nghe qua từng ý.",
            "eyebrow" => "BỐ CỤC MẪU · NỘI DUNG MINH HỌA",
            "footer" => "VietSlide · Nội dung và số liệu chỉ dùng minh họa bố cục",
            "body" if recipe_id == "vs.image-text" => "Giữ mỗi trang một ý chính.\nDùng hình để giải thích thay vì lặp lại toàn bộ nội dung.",
            "body" => "Chọn một thông điệp chính cho mỗi trang.\nSắp xếp các ý theo thứ tự dễ theo dõi.\nGiữ khoảng trống để người nghe tập trung.",
            "leftTitle" => "Hiện tại",
            "left" => "Thông tin rời rạc\nKhó theo dõi tiến độ\nNhiều nơi cập nhật",
            "rightTitle" => "Đề xuất",
            "right" => "Gom thông tin chính\nLàm rõ bước tiếp theo\nKiểm tra trên cùng bộ mẫu",
            "caption" => "Chọn ảnh phù hợp với thông điệp của trang",
            "card1Title" => "Tập trung",
            "card1" => "Mỗi nhóm chỉ giữ những ý quan trọng.",
            "card2Title" => "Dễ đọc",
            "card2" => "Phân cấp tiêu đề và nội dung rõ ràng.",
            "card3Title" => "Nhất quán",
            "card3" => "Dùng cùng nhịp khoảng cách và màu sắc.",
            "step1" => "Chuẩn bị",
            "step1Body" => "Chọn thông điệp và dữ liệu cần giữ.",
            "step2" => "Thiết kế",
            "step2Body" => "Ghép nội dung vào bố cục phù hợp.",
            "step3" => "Kiểm tra",
            "step3Body" => "Đọc lại và xem trang ở kích thước thật.",
            "value1" => "42",
            "label1" => "phút trước thử nghiệm",
            "value2" => "31",
            "label2" => "phút sau thử nghiệm",
            "value3" => "3",
            "label3" => "nhóm việc minh họa",
            _ => "Nội dung minh họa",
        };
        slots.insert(slot.key.into(), SlotValue::Text(text.into()));
    }
    Ok(Composition {
        recipe_id: recipe.id.into(),
        recipe_version: recipe.version,
        theme_id: theme_id.into(),
        slot_values: slots,
        slide_id: None,
        append: false,
    })
}
