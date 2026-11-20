//! Minecraft block-model JSON schema, adapted from MCRE's MIT-licensed asset model.
//! Source: mcre-engine/mcre, crates/mcre_assets/src/models/block.rs
//! Commit: 25eea2355d51775278a5dec4492e33edcf82eb94
//! Copyright notice and license are retained in THIRD_PARTY_LICENSES/mcre-assets-MIT.txt.
//! This file adapts the schema only; MCRE geometry/math/runtime types are not used.

use serde::Deserialize;
use std::collections::BTreeMap;

fn default_ambient_occlusion() -> bool {\n    true\n}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct BlockModelJson {
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default = "default_ambient_occlusion")]
    pub ambientocclusion: bool,
    #[serde(default)]
    pub textures: BTreeMap<String, String>,
    #[serde(default)]
    pub elements: Vec<ModelElement>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ModelElement {
    pub from: [f32; 3],
    pub to: [f32; 3],
    #[serde(default)]
    pub rotation: Option<ElementRotation>,
    pub faces: BTreeMap<String, ModelFace>,
    #[serde(default = "default_shade")]
    pub shade: bool,
}

fn default_shade() -> bool {\n    true\n}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ElementRotation {
    #[serde(default = "default_origin")]
    pub origin: [f32; 3],
    pub axis: String,
    pub angle: f32,
    #[serde(default)]
    pub rescale: bool,
}

fn default_origin() -> [f32; 3] {\n    [0.0, 0.0, 0.0]\n}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ModelFace {
    pub texture: String,
    #[serde(default)]
    pub uv: Option<[f32; 4]>,
    #[serde(default)]
    pub rotation: u16,
    #[serde(default)]
    pub cullface: Option<String>,
    #[serde(default)]
    pub tintindex: Option<u32>,
}

/// Resolves a face's texture slot against the model texture map.
/// Cycles and missing slots return errors rather than looping or silently falling back.
pub fn resolve_texture<'a>(
    model: &'a BlockModelJson,
    texture: &'a str,
) -> Result<&'a str, TextureResolveError> {
    let mut current = texture;
    let mut seen = Vec::new();
    while let Some(slot) = current.strip_prefix('#') {
        if seen.iter().any(|&previous| previous == slot) {
            return Err(TextureResolveError::Cycle(slot.to_owned()));
        }
        seen.push(slot);
        current = model
            .textures
            .get(slot)
            .ok_or_else(|| TextureResolveError::MissingSlot(slot.to_owned()))?;
    }
    if current.is_empty() || current.starts_with('#') {
        return Err(TextureResolveError::InvalidValue(current.to_owned()));
    }
    Ok(current)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextureResolveError {
    MissingSlot(String),
    Cycle(String),
    InvalidValue(String),
}

impl std::fmt::Display for TextureResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingSlot(slot) => write!(f, "missing model texture slot: #{slot}"),
            Self::Cycle(slot) => write!(f, "texture slot reference cycle at #{slot}"),
            Self::InvalidValue(value) => write!(f, "invalid resolved texture value: {value}"),
        }
    }
}
impl std::error::Error for TextureResolveError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_cube_model_with_default_fields() {
        let model: BlockModelJson = serde_json::from_str(
            r##"{
                "textures": {"all":"minecraft:block/stone"},
                "elements": [{
                    "from":[0,0,0], "to":[16,16,16],
                    "faces":{"north":{"texture":"#all"},"south":{"texture":"#all"}}
                }]
            }"##,
        )
        .unwrap();
        assert!(model.ambientocclusion);
        assert!(model.elements[0].shade);
        assert_eq!(model.elements[0].faces["north"].rotation, 0);
        assert_eq!(
            resolve_texture(&model, "#all").unwrap(),
            "minecraft:block/stone"
        );
    }

    #[test]
    fn resolves_texture_aliases_and_detects_cycles() {
        let model: BlockModelJson = serde_json::from_str(
            r##"{
                "textures":{"side":"#base","base":"minecraft:block/dirt"}
            }"##,
        )
        .unwrap();
        assert_eq!(
            resolve_texture(&model, "#side").unwrap(),
            "minecraft:block/dirt"
        );

        let cyclic: BlockModelJson = serde_json::from_str(
            r##"{
                "textures":{"a":"#b","b":"#a"}
            }"##,
        )
        .unwrap();
        assert_eq!(
            resolve_texture(&cyclic, "#a"),
            Err(TextureResolveError::Cycle("a".into()))
        );
    }

    #[test]
    fn missing_texture_slot_is_reported() {
        let model: BlockModelJson = serde_json::from_str("{}").unwrap();
        assert_eq!(
            resolve_texture(&model, "#missing"),
            Err(TextureResolveError::MissingSlot("missing".into()))
        );
    }
}
