use image::{
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::FilterType,
};
fn main() {
    let src = "assets/Lightning Pencil F Badge.png";
    println!("cargo:rerun-if-changed={src}");
    let dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let img = image::open(src).unwrap();
    let mut frames = Vec::new();
    for size in [16, 24, 32, 48, 64, 128, 256] {
        let pixels = img
            .resize_exact(size, size, FilterType::Lanczos3)
            .into_rgba8();
        if size == 128 {
            std::fs::write(dir.join("window.rgba"), pixels.as_raw()).unwrap();
        }
        frames
            .push(IcoFrame::as_png(&pixels, size, size, image::ExtendedColorType::Rgba8).unwrap());
    }
    let path = dir.join("flash.ico");
    IcoEncoder::new(std::fs::File::create(&path).unwrap())
        .encode_images(&frames)
        .unwrap();
    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set("ProductName", "Flash Draft")
        .set("FileDescription", "Flash Draft Screenplay Editor")
        .set("OriginalFilename", "Flash Draft.exe")
        .compile()
        .unwrap();
}
