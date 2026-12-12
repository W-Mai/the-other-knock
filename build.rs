//! Package original PNG plates as checked, directly borrowable MIRX textures.
use mirx::{
    Document,
    document::EncodeOptions,
    image::{ColorDescription, RawImageAsset, SampleLayout, SurfaceDescriptor},
};
use std::{
    env, fs,
    io::BufReader,
    path::{Path, PathBuf},
};

fn bake(src: &Path, output: &Path) {
    let mut decoder = png::Decoder::new(BufReader::new(fs::File::open(src).unwrap()));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    buffer.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        _ => panic!("need truecolor source {}", src.display()),
    };
    let surface = SurfaceDescriptor::new(
        info.width,
        info.height,
        SampleLayout::RGBA8888,
        ColorDescription::SRGB,
    )
    .unwrap();
    let mut doc = Document::new();
    let id = doc
        .push_image(&RawImageAsset::new(surface, &[&rgba]))
        .unwrap();
    doc.set_primary(id).unwrap();
    let encoded = doc.encode(&EncodeOptions::new()).unwrap();
    mirx::Reader::open(&encoded)
        .unwrap()
        .primary()
        .unwrap()
        .unwrap()
        .image()
        .unwrap()
        .unwrap();
    fs::write(output, encoded).unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=assets/art");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for entry in fs::read_dir("assets/art").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|s| s == "png") {
            bake(
                &path,
                &out.join(path.file_name().unwrap()).with_extension("mirx"),
            );
        }
    }
}
