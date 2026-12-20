//! Tests against a real Terraria installation.
//!
//! Skipped unless `TERRARIA_DIR` points at the game. The installation is only
//! read, never modified.

use std::path::{Path, PathBuf};
use terraria_assets::TerrariaInstall;
use terraria_assets::xnb::Xnb;

fn install() -> Option<TerrariaInstall> {
    let dir = std::env::var_os("TERRARIA_DIR")?;
    Some(TerrariaInstall::open(Path::new(&dir)).expect("open Terraria install"))
}

fn collect_xnb(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_xnb(&path, out);
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xnb"))
        {
            out.push(path);
        }
    }
}

#[test]
fn installation_is_recognized() {
    let Some(install) = install() else {
        eprintln!("skipping installation_is_recognized: TERRARIA_DIR not set");
        return;
    };
    assert_eq!(install.evidence().steam_app_id, 105_600);
    assert!(install.evidence().content_entries > 0);
    eprintln!("install: {}", install.root().display());
    eprintln!("content entries: {}", install.evidence().content_entries);
}

#[test]
fn all_fonts_parse() {
    let Some(install) = install() else {
        eprintln!("skipping all_fonts_parse: TERRARIA_DIR not set");
        return;
    };
    let mut files = Vec::new();
    collect_xnb(&install.content_dir().join("Fonts"), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no font XNB files");
    for path in &files {
        let xnb = Xnb::from_path(path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        let font = xnb
            .dynamic_sprite_font()
            .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        assert_ne!(font.pages(), []);
        for page in font.pages() {
            assert!(page.texture().width() > 0 && page.texture().height() > 0);
            assert_eq!(page.glyphs().len(), page.characters().len());
        }
        eprintln!(
            "{}: {} pages, {} glyphs",
            path.display(),
            font.pages().len(),
            font.pages()
                .iter()
                .map(|page| page.glyphs().len())
                .sum::<usize>()
        );
    }
}

#[test]
fn all_sounds_parse() {
    let Some(install) = install() else {
        eprintln!("skipping all_sounds_parse: TERRARIA_DIR not set");
        return;
    };
    let mut files = Vec::new();
    collect_xnb(&install.content_dir().join("Sounds"), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no sound XNB files");
    let mut samples = 0usize;
    for path in &files {
        let xnb = Xnb::from_path(path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        let sound = xnb
            .sound_effect()
            .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        assert!(sound.format().len() >= 16);
        assert_ne!(sound.samples(), []);
        samples += sound.samples().len();
    }
    eprintln!("parsed {} sounds, {samples} sample bytes", files.len());
}

#[test]
fn all_effects_parse() {
    let Some(install) = install() else {
        eprintln!("skipping all_effects_parse: TERRARIA_DIR not set");
        return;
    };
    for name in ["PixelShader.xnb", "ScreenShader.xnb", "TileShader.xnb"] {
        let path = install.content_dir().join(name);
        let xnb = Xnb::from_path(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        let effect = xnb
            .effect()
            .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        assert_ne!(effect.bytecode(), []);
        eprintln!("{name}: {} bytes", effect.bytecode().len());
    }
}

#[test]
fn catalog_and_cache_load_real_assets() {
    use terraria_assets::{Asset, AssetCache, AssetCatalog};

    let Some(install) = install() else {
        eprintln!("skipping catalog_and_cache_load_real_assets: TERRARIA_DIR not set");
        return;
    };
    let catalog = AssetCatalog::scan(&install).unwrap();
    assert!(catalog.len() > 16_000);
    let paths: Vec<_> = catalog
        .entries()
        .map(|(path, _)| path.to_path_buf())
        .collect();
    let texture = paths
        .iter()
        .find(|path| path.starts_with("Images") && path.extension().is_some_and(|ext| ext == "xnb"))
        .unwrap();
    let font = paths.iter().find(|path| path.starts_with("Fonts")).unwrap();
    let sound = paths
        .iter()
        .find(|path| path.starts_with("Sounds"))
        .unwrap();
    let effect = paths
        .iter()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "PixelShader.xnb")
        })
        .unwrap();
    let mut cache = AssetCache::new(catalog);
    assert!(matches!(&*cache.load(texture).unwrap(), Asset::Texture(_)));
    assert!(matches!(&*cache.load(font).unwrap(), Asset::Font(_)));
    assert!(matches!(&*cache.load(sound).unwrap(), Asset::Sound(_)));
    assert!(matches!(&*cache.load(effect).unwrap(), Asset::Effect(_)));
    assert_eq!(cache.cached_len(), 4);
}

#[test]
fn content_sample_parses_and_roundtrips() {
    let Some(install) = install() else {
        eprintln!("skipping content_sample_parses_and_roundtrips: TERRARIA_DIR not set");
        return;
    };
    let mut files = Vec::new();
    collect_xnb(install.content_dir(), &mut files);
    files.sort();
    assert!(files.len() > 1_000, "unexpectedly small Content folder");

    let step = (files.len() / 120).max(1);
    let mut checked = 0usize;
    let mut textures = 0usize;
    for path in files.iter().step_by(step) {
        let xnb = Xnb::from_path(path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        if xnb.primary_reader().type_name() == "Texture2DReader" {
            let texture = xnb
                .texture2d()
                .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
            assert!(texture.width() > 0 && texture.height() > 0);
            let rgba = texture.to_rgba8();
            assert_eq!(
                rgba.len(),
                texture.width() as usize * texture.height() as usize * 4
            );
            textures += 1;
        }
        let rebuilt = xnb.to_uncompressed_file().unwrap();
        let reparsed = Xnb::parse(&rebuilt).unwrap();
        assert_eq!(reparsed.primary_data(), xnb.primary_data());
        checked += 1;
    }
    eprintln!("checked {checked} files, decoded {textures} textures");
    assert!(checked >= 100);
    assert!(textures > 50);
}
