use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, LazyLock, Mutex},
};

use ttf_parser::{Face, Tag, cmap};
use usvg::{FontResolver, fontdb};

const MAX_CACHED_CMAP_BYTES: usize = 4 * 1024 * 1024;
const MAX_CACHED_FACES: usize = 512;
const MAX_CACHED_FONT_BYTES: usize = 32 * 1024 * 1024;

/// Process-shared font data and character-map cache for diagram and preview
/// SVG rasterization. Reusing one bounded cache across renders avoids copying
/// large CJK font files and cloning `fontdb::Database` on every background
/// worker thread.
static SYSTEM_FONT_CACHE: LazyLock<DiagramFontCache> =
    LazyLock::new(|| DiagramFontCache::new(super::DIAGRAM_FONT_DB.clone(), MAX_CACHED_FONT_BYTES));

pub(super) fn system_resolver() -> FontResolver<'static> {
    SYSTEM_FONT_CACHE.resolver()
}

pub(super) struct DiagramFontCache {
    catalog: Arc<fontdb::Database>,
    inner: Arc<Mutex<RenderFonts>>,
}

impl DiagramFontCache {
    pub(super) fn new(catalog: Arc<fontdb::Database>, max_font_bytes: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(RenderFonts::new(
                catalog.clone(),
                max_font_bytes,
            ))),
            catalog,
        }
    }

    pub(super) fn resolver(&self) -> FontResolver<'static> {
        let cache = self.inner.clone();
        let catalog = self.catalog.clone();
        let primary_cache = cache.clone();
        let primary_catalog = catalog.clone();
        let default_font = FontResolver::default_font_selector();
        FontResolver {
            select_font: Box::new(move |font, db| {
                let mut query_db = primary_catalog.clone();
                let original = default_font(font, &mut query_db)?;
                Some(
                    primary_cache
                        .lock()
                        .ok()?
                        .select(&primary_catalog, original, db),
                )
            }),
            select_fallback: Box::new(move |character, used, db| {
                let mut cache = cache.lock().ok()?;
                let RenderFonts {
                    database,
                    maps,
                    selected,
                    ..
                } = &mut *cache;
                let base = database.face(*used.first()?)?;
                // Match usvg's fallback ordering and style compatibility rules.
                let face = catalog.faces().find(|face| {
                    !used.contains(selected.get(&face.id).unwrap_or(&face.id))
                        && (face.style == base.style
                            || face.weight == base.weight
                            || face.stretch == base.stretch)
                        && maps.supports(&catalog, face.id, character)
                })?;
                Some(cache.select(&catalog, face.id, db))
            }),
        }
    }
}

#[cfg(test)]
pub(super) fn resolver(catalog: Arc<fontdb::Database>) -> FontResolver<'static> {
    DiagramFontCache::new(catalog, MAX_CACHED_FONT_BYTES).resolver()
}

struct RenderFonts {
    database: Arc<fontdb::Database>,
    maps: CharacterMaps,
    selected: HashMap<fontdb::ID, fontdb::ID>,
    files: HashMap<PathBuf, fontdb::Source>,
    remaining_bytes: usize,
}

impl RenderFonts {
    fn new(database: Arc<fontdb::Database>, remaining_bytes: usize) -> Self {
        Self {
            database,
            maps: CharacterMaps::new(MAX_CACHED_CMAP_BYTES),
            selected: HashMap::new(),
            files: HashMap::new(),
            remaining_bytes,
        }
    }

    fn select(
        &mut self,
        catalog: &fontdb::Database,
        original: fontdb::ID,
        output: &mut Arc<fontdb::Database>,
    ) -> fontdb::ID {
        let id = match self.selected.get(&original) {
            Some(&id) => id,
            None => {
                let id = self.cache_face(catalog, original).unwrap_or(original);
                self.selected.insert(original, id);
                id
            }
        };
        // The render database only grows, even when a nested SVG uses an
        // earlier snapshot. All IDs previously returned remain valid.
        output.clone_from(&self.database);
        id
    }

    fn cache_face(&mut self, catalog: &fontdb::Database, id: fontdb::ID) -> Option<fontdb::ID> {
        let mut face = catalog.face(id)?.clone();
        let fontdb::Source::File(path) = &face.source else {
            return None;
        };
        face.source = match self.files.get(path) {
            Some(source) => source.clone(),
            None => {
                let data = catalog.with_face_data(id, |data, _| {
                    (data.len() <= self.remaining_bytes).then(|| data.to_vec())
                })??;
                self.remaining_bytes -= data.len();
                let source = fontdb::Source::Binary(Arc::new(data));
                self.files.insert(path.clone(), source.clone());
                source
            }
        };
        Some(Arc::make_mut(&mut self.database).push_face_info(face))
    }
}

struct CharacterMaps {
    tables: HashMap<fontdb::ID, Option<Box<[u8]>>>,
    remaining_bytes: usize,
}

impl CharacterMaps {
    fn new(remaining_bytes: usize) -> Self {
        Self {
            tables: HashMap::new(),
            remaining_bytes,
        }
    }

    fn supports(&mut self, db: &fontdb::Database, id: fontdb::ID, character: char) -> bool {
        if let Some(table) = self.tables.get(&id) {
            return has_glyph(table.as_deref(), character);
        }

        // A file-backed font is opened and mapped on every with_face_data call.
        // Keep only the cmap table for repeated probes during this SVG parse.
        db.with_face_data(id, |data, index| {
            let table = Face::parse(data, index)
                .ok()
                .and_then(|face| face.raw_face().table(Tag::from_bytes(b"cmap")));
            let length = table.map_or(0, <[u8]>::len);
            if length <= self.remaining_bytes && self.tables.len() < MAX_CACHED_FACES {
                self.tables.insert(id, table.map(Box::from));
                self.remaining_bytes -= length;
            }
            has_glyph(table, character)
        })
        .unwrap_or(false)
    }
}

fn has_glyph(data: Option<&[u8]>, character: char) -> bool {
    data.and_then(cmap::Table::parse).is_some_and(|table| {
        table.subtables.into_iter().any(|subtable| {
            subtable.is_unicode() && subtable.glyph_index(u32::from(character)).is_some()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const CJK_FONT: &[u8] = include_bytes!("../../../crates/pdf/fonts/NotoSansSC-Regular.otf");

    #[test]
    fn diagram_font_fallback_matches_usvg_order_and_exclusions() {
        let mut db = fontdb::Database::new();
        db.load_font_data(CJK_FONT.to_vec());
        let face = db.faces().next().unwrap().clone();
        let first = db.push_face_info(face.clone());
        let second = db.push_face_info(face.clone());
        let base = face.id;
        let mut db = Arc::new(db);
        let cached = resolver(db.clone()).select_fallback;
        let default = FontResolver::default_fallback_selector();

        for (used, expected) in [
            (&[base][..], Some(first)),
            (&[base, first][..], Some(second)),
            (&[base, first, second][..], None),
        ] {
            for character in ['中', '文', '\u{10ffff}'] {
                assert_eq!(
                    cached(character, used, &mut db),
                    default(character, used, &mut db)
                );
            }
            assert_eq!(cached('中', used, &mut db), expected);
        }
    }

    #[test]
    fn diagram_font_coverage_reuses_file_data_within_its_budget() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fallback.otf");
        fs::write(&path, CJK_FONT).unwrap();
        let mut db = fontdb::Database::new();
        db.load_font_file(&path).unwrap();
        let id = db.faces().next().unwrap().id;
        let mut cached = CharacterMaps::new(MAX_CACHED_CMAP_BYTES);
        let mut uncached = CharacterMaps::new(0);

        assert!(cached.supports(&db, id, '中'));
        assert!(uncached.supports(&db, id, '中'));
        assert!(uncached.tables.is_empty());
        fs::remove_file(path).unwrap();
        assert!(cached.supports(&db, id, '文'));
        assert!(!cached.supports(&db, id, '\u{10ffff}'));
        assert!(!uncached.supports(&db, id, '文'));
    }

    #[test]
    fn diagram_font_data_reuses_selected_files_within_its_budget() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("outline.otf");
        fs::write(&path, CJK_FONT).unwrap();
        let mut catalog = fontdb::Database::new();
        catalog.load_font_file(&path).unwrap();
        let face = catalog.faces().next().unwrap().clone();
        let first = face.id;
        let second = catalog.push_face_info(face);
        let catalog = Arc::new(catalog);
        let mut output = catalog.clone();
        let mut cached = RenderFonts::new(catalog.clone(), CJK_FONT.len());
        let mut uncached = RenderFonts::new(catalog.clone(), CJK_FONT.len() - 1);

        assert_eq!(uncached.select(&catalog, first, &mut output), first);
        let loaded_first = cached.select(&catalog, first, &mut output);
        assert_ne!(loaded_first, first);
        fs::remove_file(path).unwrap();
        let loaded_second = cached.select(&catalog, second, &mut output);
        assert_ne!(loaded_second, second);
        for id in [loaded_first, loaded_second] {
            assert_eq!(
                output.with_face_data(id, |data, index| (data == CJK_FONT, index)),
                Some((true, 0))
            );
        }
        assert_eq!(cached.files.len(), 1);
        assert_eq!(cached.remaining_bytes, 0);
    }

    #[test]
    fn shared_diagram_font_cache_reuses_database_and_file_data_across_renders() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("shared.otf");
        fs::write(&path, CJK_FONT).unwrap();
        let mut catalog = fontdb::Database::new();
        catalog.load_font_file(&path).unwrap();
        markion::configure_generic_font_families(&mut catalog);
        let catalog = Arc::new(catalog);
        let shared = DiagramFontCache::new(catalog.clone(), MAX_CACHED_FONT_BYTES);

        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><text x="4" y="24" font-family="sans-serif" font-size="16" fill="#000000">中文</text></svg>"##;
        let opts1 = usvg::Options {
            font_resolver: shared.resolver(),
            fontdb: catalog.clone(),
            ..usvg::Options::default()
        };
        let tree1 = usvg::Tree::from_str(svg, &opts1).unwrap();
        assert!(!tree1.root().children().is_empty());

        // Removing the backing file proves a second render reuses the shared
        // in-memory copy rather than reading disk again.
        fs::remove_file(&path).unwrap();
        let opts2 = usvg::Options {
            font_resolver: shared.resolver(),
            fontdb: catalog.clone(),
            ..usvg::Options::default()
        };
        let tree2 = usvg::Tree::from_str(svg, &opts2).unwrap();
        assert!(!tree2.root().children().is_empty());

        let state = shared.inner.lock().unwrap();
        assert_eq!(state.files.len(), 1);
    }
}
