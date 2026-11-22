//! Minimal vanilla block-model parent resolver.
//! It keeps the existing parsed model schema intact and merges inheritance
//! in a separate layer so the parser remains usable for raw JSON.

use crate::model_json::{BlockModelJson, ModelElement};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelResolveError {
    MissingModel(String),
    InvalidJson { model: String, message: String },
    ParentCycle(String),
}

impl std::fmt::Display for ModelResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingModel(id) => write!(f, "missing model: {id}"),
            Self::InvalidJson { model, message } => {
                write!(f, "invalid model JSON for {model}: {message}")
            }
            Self::ParentCycle(id) => write!(f, "model parent cycle at {id}"),
        }
    }
}
impl std::error::Error for ModelResolveError {}

#[derive(Deserialize)]
struct RawModel {
    #[serde(default)]
    parent: Option<String>,
    #[serde(default)]
    ambientocclusion: Option<bool>,
    #[serde(default)]
    textures: BTreeMap<String, String>,
    #[serde(default)]
    elements: Option<Vec<ModelElement>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedModel {
    pub ambientocclusion: bool,
    pub textures: BTreeMap<String, String>,
    pub elements: Vec<ModelElement>,
}

impl ResolvedModel {
    pub fn as_model_json(&self) -> BlockModelJson {
        BlockModelJson {
            parent: None,
            ambientocclusion: self.ambientocclusion,
            textures: self.textures.clone(),
            elements: self.elements.clone(),
        }
    }
}

/// Resolves a model and its parents. The loader returns JSON text for model IDs.
/// Parent IDs without a namespace are interpreted in the minecraft namespace.
/// Texture maps are inherited then overridden by the child; elements and AO are
/// inherited unless explicitly present in the child JSON.
pub fn resolve_model<F>(model_id: &str, mut load: F) -> Result<ResolvedModel, ModelResolveError>
where
    F: FnMut(&str) -> Option<String>,
{
    fn visit<F>(
        id: &str,
        load: &mut F,
        visiting: &mut HashSet<String>,
    ) -> Result<ResolvedModel, ModelResolveError>
    where
        F: FnMut(&str) -> Option<String>,
    {
        let id = normalize_model_id(id);
        if !visiting.insert(id.clone()) {
            return Err(ModelResolveError::ParentCycle(id));
        }

        // Vanilla built-in parents are special generated/entity models and have
        // no parent JSON file. They contribute no elements or texture slots.
        if id == "minecraft:builtin/generated" || id == "minecraft:builtin/entity" {
            visiting.remove(&id);
            return Ok(ResolvedModel {
                ambientocclusion: true,
                textures: BTreeMap::new(),
                elements: Vec::new(),
            });
        }

        let json = load(&id).ok_or_else(|| ModelResolveError::MissingModel(id.clone()))?;
        let raw: RawModel =
            serde_json::from_str(&json).map_err(|error| ModelResolveError::InvalidJson {
                model: id.clone(),
                message: error.to_string(),
            })?;

        let mut resolved = if let Some(parent) = raw.parent.as_deref() {
            visit(&normalize_model_id(parent), load, visiting)?
        } else {
            ResolvedModel {
                ambientocclusion: true,
                textures: BTreeMap::new(),
                elements: Vec::new(),
            }
        };

        for (slot, value) in raw.textures {
            resolved.textures.insert(slot, value);
        }
        if let Some(elements) = raw.elements {
            resolved.elements = elements;
        }
        if let Some(ambientocclusion) = raw.ambientocclusion {
            resolved.ambientocclusion = ambientocclusion;
        }
        visiting.remove(&id);
        Ok(resolved)
    }

    visit(model_id, &mut load, &mut HashSet::new())
}

fn normalize_model_id(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loader<'a>(entries: &'a [(&'a str, &'a str)]) -> impl FnMut(&str) -> Option<String> + 'a {
        move |id| {
            entries
                .iter()
                .find(|(key, _)| *key == id)
                .map(|(_, json)| json.to_string())
        }
    }

    #[test]
    fn child_inherits_elements_ao_and_overrides_textures() {
        let models = [
            (
                "minecraft:block/base",
                r##"{"ambientocclusion":false,"textures":{"side":"minecraft:block/stone"},"elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{"north":{"texture":"#side"}}}]}"##,
            ),
            (
                "minecraft:block/child",
                r#"{"parent":"block/base","textures":{"side":"minecraft:block/dirt","top":"minecraft:block/grass"}} "#,
            ),
        ];
        let resolved = resolve_model("block/child", loader(&models)).unwrap();
        assert!(!resolved.ambientocclusion);
        assert_eq!(resolved.elements.len(), 1);
        assert_eq!(resolved.textures["side"], "minecraft:block/dirt");
        assert_eq!(resolved.textures["top"], "minecraft:block/grass");
    }

    #[test]
    fn explicit_empty_elements_replace_parent_geometry() {
        let models = [
            (
                "minecraft:block/base",
                r#"{"elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{"north":{"texture":"x"}}}]}"#,
            ),
            (
                "minecraft:block/empty",
                r#"{"parent":"block/base","elements":[]}"#,
            ),
        ];
        let resolved = resolve_model("block/empty", loader(&models)).unwrap();
        assert!(resolved.elements.is_empty());
    }

    #[test]
    fn child_can_override_ambient_occlusion() {
        let models = [
            ("minecraft:block/base", r#"{"ambientocclusion":false}"#),
            (
                "minecraft:block/child",
                r#"{"parent":"block/base","ambientocclusion":true}"#,
            ),
        ];
        assert!(
            resolve_model("block/child", loader(&models))
                .unwrap()
                .ambientocclusion
        );
    }

    #[test]
    fn reports_missing_parent_and_cycles() {
        let missing = [("minecraft:block/child", r#"{"parent":"block/nope"}"#)];
        assert_eq!(
            resolve_model("block/child", loader(&missing)),
            Err(ModelResolveError::MissingModel(
                "minecraft:block/nope".into()
            ))
        );
        let cyclic = [
            ("minecraft:block/a", r#"{"parent":"block/b"}"#),
            ("minecraft:block/b", r#"{"parent":"block/a"}"#),
        ];
        assert_eq!(
            resolve_model("block/a", loader(&cyclic)),
            Err(ModelResolveError::ParentCycle("minecraft:block/a".into()))
        );
    }

    #[test]
    fn recognizes_vanilla_builtin_parent_ids() {
        let resolved = resolve_model("builtin/generated", |_| None).unwrap();
        assert!(resolved.elements.is_empty());
        assert!(resolved.textures.is_empty());
    }
}
