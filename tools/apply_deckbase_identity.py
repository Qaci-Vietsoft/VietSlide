from pathlib import Path
BASE = Path(__file__).resolve().parent.parent / 'deckcraft-base'
changed = []
def edit(name, pairs):
    p = BASE / name
    old = p.read_text(encoding='utf-8')
    s = old
    for a, b in pairs:
        s = s.replace(a, b)
    if s != old:
        if not s.startswith('// VietSlide fork:'):
            s = '// VietSlide fork: application identity and upstream-service isolation. Original licenses retained.\n' + s
        p.write_text(s, encoding='utf-8')
        changed.append(name)
edit('crates/ui-egui/src/os_window.rs', [
    ('"ai.storyteller.deckcraft"', '"local.vietslide.deckbase"'),
    ('"ai.storyteller.deckcraft.nightly-v1"', '"local.vietslide.deckbase.nightly-v1"'),
    ('"DeckCraft"', '"VietSlide"'), ('"DeckCraft Nightly"', '"VietSlide Nightly"'),
    ('pub const fn stable_services_for(identity: LaunchIdentity)', 'pub const fn stable_services_for(_identity: LaunchIdentity)'),
    ('matches!(identity, LaunchIdentity::Stable)', 'false'),
    ('assert!(stable_services_for(LaunchIdentity::Stable));', 'assert!(!stable_services_for(LaunchIdentity::Stable));'),
    ('fn nightly_identity_is_distinct_and_never_enables_stable_services()', 'fn fork_identities_are_distinct_and_never_enable_upstream_services()')])
edit('crates/ui-egui/src/flavor.rs', [('"DeckCraft Nightly"', '"VietSlide Nightly"'), ('"DeckCraft"', '"VietSlide"')])
edit('crates/ui-egui/src/ribbon/title_bar.rs', [('|| "DeckCraft".into()', '|| "VietSlide".into()')])
for name in ['crates/ui-egui/src/backstage/files.rs', 'crates/ui-egui/src/backstage/info.rs']:
    edit(name, [('Picture::svg(tl!("DeckCraft"), include_bytes!("../../../../assets/app-icon/deckcraft-mark.svg"))', 'Picture::svg(tl!("VietSlide"), include_bytes!("../../../../assets/app-icon/vietslide-mark.svg"))'),
        ('Text::new(tl!("DeckCraft"))', 'Text::new(tl!("VietSlide"))'),
        ('Span::new(tl!("DeckCraft"))', 'Span::new(tl!("VietSlide"))'),
        ('"Source on GitHub"', '"Upstream source (DeckCraft)"'),
        ('"Join our community on Discord"', '"DeckCraft upstream community"')])
edit('crates/ui-egui/src/dialogs/about.rs', [
    ('"Presentations and slide shows, rebuilt from scratch in pure Rust."', '"VietSlide is based on the DeckCraft Rust presentation editor."'),
    ('"An open-source, clean-room project. Not affiliated with Microsoft."', '"An open-source development fork. Original contributor credits are retained."'),
    ('assets/app-icon/deckcraft-mark.svg', 'assets/app-icon/vietslide-mark.svg'),
    ('"Join our community on Discord"', '"DeckCraft upstream community"'),
    ('"Source on GitHub"', '"Upstream source (DeckCraft)"')])
edit('crates/ui-egui/src/dialogs/updates_ui.rs', [
    ('"DeckCraft Nightly is updated by ArtCraft Launcher"', '"Updates are not configured for this VietSlide development build."'),
    ('assert!(app.updates_rt.stable_services, "the test binary is a stable launch");', 'assert!(!app.updates_rt.stable_services, "VietSlide must not use the upstream update feed");'),
    ('fn a_nightly_launch_never_starts_the_stable_updater()', 'fn the_fork_never_starts_the_upstream_updater()')])
edit('apps/deckcraft/src/platform_dir.rs', [
    ('Library/Application Support/DeckCraft', 'Library/Application Support/VietSlide-DeckBase'),
    ('join("DeckCraft")', 'join("VietSlide-DeckBase")'), ('join("deckcraft")', 'join("vietslide-deckbase")')])
edit('apps/deckcraft/src/app_dirs.rs', [
    ('DataDir { dir: Some(root), mode: Mode::Override } => Some(root.join("Recovery")),', 'DataDir { dir: Some(root), .. } => Some(root.join("Recovery")),'),
    ('_ => deckcraft_engine::recovery::default_dir(),', '_ => None,'),
    ('DataDir { dir: Some(root), mode: Mode::Override } => Some(root.join("Dictionaries").join("user.dic")),', 'DataDir { dir: Some(root), .. } => Some(root.join("Dictionaries").join("user.dic")),'),
    ('Library/Application Support/DeckCraft', 'Library/Application Support/VietSlide-DeckBase'),
    ('join("DeckCraft")', 'join("VietSlide-DeckBase")'), ('join("deckcraft")', 'join("vietslide-deckbase")'),
    ('assert_eq!(recovery_dir_for(&stable), deckcraft_engine::recovery::default_dir());', 'assert_eq!(recovery_dir_for(&stable), None);')])
edit('apps/deckcraft/src/profile_root.rs', [
    ('pub const APP_ID: &str = "deckcraft";', 'pub const APP_ID: &str = "vietslide-deckbase";'),
    ('&["DeckCraft", "deckcraft"]', '&["VietSlide-DeckBase", "vietslide-deckbase"]'),
    ('display_name: "DeckCraft"', 'display_name: "VietSlide"'),
    ('stable_package_id: "ai.storyteller.deckcraft"', 'stable_package_id: "local.vietslide.deckbase"'),
    ('nightly_package_id: "ai.storyteller.deckcraft.nightly"', 'nightly_package_id: "local.vietslide.deckbase.nightly"')])
edit('apps/deckcraft/src/main.rs', [
    ('LogNames::new("deckcraft")', 'LogNames::new("vietslide")'),
    ('assets/app-icon/hicolor/128x128/apps/ai.storyteller.deckcraft.png', 'assets/app-icon/vietslide-128.png'),
    ('assets/app-icon/hicolor/256x256/apps/ai.storyteller.deckcraft.png', 'assets/app-icon/vietslide-256.png'),
    ('assets/app-icon/deckcraft-nightly.png', 'assets/app-icon/vietslide-256.png'),
    ('id: "deckcraft",', 'id: "vietslide",'),
    ('if !nightly\n        && let Some(done)', 'if !nightly\n        && deckcraft_ui_egui::os_window::stable_services_allowed()\n        && let Some(done)'),
    ('if !nightly && let Location::Dir(dir)', 'if !nightly && deckcraft_ui_egui::os_window::stable_services_allowed() && let Location::Dir(dir)'),
    ('if !nightly {\n                // Nightly is managed', 'if !nightly && deckcraft_ui_egui::os_window::stable_services_allowed() {\n                // Nightly is managed'),
    ('"DeckCraft Nightly"', '"VietSlide Nightly"'),
    ('"DeckCraft {}', '"VietSlide {}'), ('"deckcraft {}', '"VietSlide {}'),
    ('"Usage: deckcraft ', '"Usage: VietSlide '),
    ('logs::crash::install("DeckCraft"', 'logs::crash::install("VietSlide"')])
edit('apps/deckcraft/src/build_channel.rs', [('"../../assets/app-icon/deckcraft.ico"', '"../../assets/app-icon/vietslide.ico"')])
edit('apps/deckcraft/build.rs', [
    ('"ProductName", if nightly { "DeckCraft Nightly" } else { "DeckCraft" }', '"ProductName", if nightly { "VietSlide Nightly" } else { "VietSlide" }'),
    ('"DeckCraft Nightly presentations"', '"VietSlide Nightly presentations"'), ('"DeckCraft presentations"', '"VietSlide presentations"'),
    ('"CompanyName", "Learning Machines LLC"', '"CompanyName", "VietSlide fork; based on DeckCraft"'),
    ('"OriginalFilename", "deckcraft.exe"', '"OriginalFilename", "VietSlide.exe"'),
    ('"InternalName", "deckcraft"', '"InternalName", "vietslide"')])
print('Changed identity files:', *changed, sep='\n')
