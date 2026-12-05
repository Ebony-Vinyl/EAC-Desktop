fn main() {
    // 把应用内同款鲸鱼图标（resources/icon.ico，源自 icon.png）嵌进 Windows EXE。
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("resources/icon.ico")
            .compile()
            .unwrap();
    }
}
