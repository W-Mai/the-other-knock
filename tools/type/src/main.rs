//! Offline type subsetter. The game only needs the two resulting MIRX files.
use ab_glyph::{Font as _, FontRef, ScaleFont as _};
use mirx::{
    Document,
    document::EncodeOptions,
    font::{
        CmapEntry, Font, FontAdvanceSource, FontAsset, FontFace, FontRepresentation, GlyphId,
        GlyphMap, GlyphSurfaceAsset, RasterMetrics, RawGlyphs, RepresentationAsset,
    },
    image::{AtlasMap, Region, SampleLayout},
    reader::PayloadLimits,
    types::Fixed,
};
use std::{collections::BTreeSet, env, fs};

fn fx(v: f32) -> Fixed {
    Fixed::from_ratio((v * 256.0).round() as i32, 256)
}

fn bake(face: &FontRef<'_>, chars: BTreeSet<char>, em: u16, stem: &str) {
    // ab_glyph scales by line height, MIRX uses em units.
    let scale = em as f32 * face.height_unscaled() / face.units_per_em().unwrap();
    let scaled = face.as_scaled(scale);
    let mut advances = Vec::new();
    let mut cmap = Vec::new();
    let mut metrics = Vec::new();
    let mut regions = Vec::new();
    let mut pixels = Vec::new();
    let pitch = usize::from(em) * 18;
    let (mut x, mut y, mut row_h) = (0usize, 0usize, 0usize);
    let mut fallback = 0;
    for ch in chars {
        let id = face.glyph_id(ch);
        if id.0 == 0 {
            eprintln!("skipping unsupported {ch:?}");
            continue;
        }
        let n = cmap.len() as u16;
        if ch == '?' {
            fallback = n;
        }
        let outline = face.outline_glyph(id.with_scale(scale));
        let (left, top, w, h) = outline
            .as_ref()
            .map(|g| {
                let b = g.px_bounds();
                (b.min.x, -b.min.y, b.width() as usize, b.height() as usize)
            })
            .unwrap_or((0., 0., 1, 1));
        if x + w + 2 > pitch {
            x = 0;
            y += row_h;
            row_h = 0;
        }
        row_h = row_h.max(h + 2);
        pixels.resize(pitch * (y + row_h), 0);
        if let Some(g) = outline {
            g.draw(|gx, gy, a| {
                pixels[(gy as usize + 1 + y) * pitch + x + 1 + gx as usize] =
                    (a * 255.).round() as u8
            });
        }
        cmap.push(CmapEntry::new(ch, GlyphId::new(n)));
        advances.push(fx(scaled.h_advance(id)));
        metrics.push(RasterMetrics::new(fx(left - 1.), fx(top + 1.)));
        regions.push(Region::new(x as u32, y as u32, (w + 2) as u32, (h + 2) as u32).unwrap());
        x += w + 2;
    }
    let atlas = AtlasMap::new(pitch as u32, (pixels.len() / pitch) as u32, &regions).unwrap();
    let map = GlyphMap::atlas(atlas);
    let raw = RawGlyphs::builder(map, SampleLayout::A8)
        .build(&pixels)
        .unwrap();
    let surfaces = [GlyphSurfaceAsset::raw(raw)];
    let reps = [RepresentationAsset::new(
        FontRepresentation::coverage(8, em, pixels.len() as u32).unwrap(),
        0,
    )
    .with_atlas_map(0)];
    let header = FontFace::new(
        em,
        GlyphId::new(fallback),
        cmap.len() as u16,
        fx(0.90 * em as f32),
        fx(-0.15 * em as f32),
        Fixed::ZERO,
    )
    .unwrap();
    let maps = [atlas];
    let font = Font::from_asset(
        FontAsset::new(header, &cmap, FontAdvanceSource::Advances(&advances))
            .with_rasters(&reps, &metrics, &surfaces)
            .with_atlas_maps(&maps),
        &PayloadLimits::HOST,
    )
    .unwrap();
    let mut doc = Document::new();
    doc.push_font(&font).unwrap();
    let bytes = doc.encode(&EncodeOptions::new()).unwrap();
    println!("{stem} · {} glyphs · {} bytes", cmap.len(), bytes.len());
    fs::write(format!("assets/fonts/{stem}.mirx"), bytes).unwrap();
    fs::write(
        format!("assets/fonts/{stem}.txt"),
        cmap.iter().map(|e| e.scalar()).collect::<String>(),
    )
    .unwrap();
}

fn main() {
    let bytes = fs::read(
        env::args()
            .nth(1)
            .expect("provide the Noto Serif SC SemiBold TTF or EOT"),
    )
    .unwrap();
    let ttf = if bytes.get(34..36) == Some(b"LP") {
        let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        &bytes[bytes.len() - len..]
    } else {
        &bytes
    };
    let face = FontRef::try_from_slice(ttf).expect("Noto Serif SC");
    let mut chars: BTreeSet<char> = (' '..='~').collect();
    chars.extend("替我回家。门，的在了你敲声外里「」影子听几次第个一二三四五六七八九零十，。？！——……、：；·—『』".chars());
    for file in fs::read_dir("src").unwrap() {
        let p = file.unwrap().path();
        if p.extension().is_some_and(|s| s == "rs") {
            chars.extend(
                fs::read_to_string(p)
                    .unwrap()
                    .chars()
                    .filter(|c| !c.is_ascii() && !c.is_whitespace()),
            );
        }
    }
    bake(&face, chars, 48, "story");
    bake(
        &face,
        " ?替我回家谁在门外里人换影儿合锁无名替身空位分机风声"
            .chars()
            .collect(),
        176,
        "title",
    );
}
