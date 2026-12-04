use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::models::PresetConfigOverrides;

const TAG_CATALOG_JSON: &str = include_str!("../../src/constants/experimentTags.json");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagSpec {
    pub id: String,
    #[serde(default)]
    pub auto_on: Vec<String>,
    #[serde(default)]
    pub auto_off: Vec<String>,
    #[serde(default)]
    pub lock_off: Vec<String>,
    #[serde(default)]
    pub prompt_redline: String,
    #[serde(default)]
    pub observer_calibration: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryPairSpec {
    pub left: TagSpec,
    pub right: TagSpec,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagCatalog {
    pub main_tones: Vec<TagSpec>,
    pub boundary_pairs: Vec<BoundaryPairSpec>,
}

struct CompiledTagCatalog {
    catalog: TagCatalog,
    by_id: HashMap<String, TagSpec>,
}

static CATALOG: LazyLock<CompiledTagCatalog> = LazyLock::new(|| {
    let catalog: TagCatalog =
        serde_json::from_str(TAG_CATALOG_JSON).expect("valid src/constants/experimentTags.json");
    let mut by_id = HashMap::new();
    for spec in &catalog.main_tones {
        by_id.insert(spec.id.clone(), spec.clone());
    }
    for pair in &catalog.boundary_pairs {
        by_id.insert(pair.left.id.clone(), pair.left.clone());
        by_id.insert(pair.right.id.clone(), pair.right.clone());
    }
    CompiledTagCatalog { catalog, by_id }
});

pub fn tag_catalog() -> &'static TagCatalog {
    &CATALOG.catalog
}

pub fn find_tag_spec(tag_id: &str) -> Option<&'static TagSpec> {
    CATALOG.by_id.get(tag_id.trim())
}

/// 按唯一标签规范与互斥组约束规范化标签列表（最多 1 个主基调 + 每组最多 1 个附加规则）。
pub fn normalize_tags(raw_tags: &[String]) -> Vec<String> {
    let cat = tag_catalog();
    let mut main_tone: Option<String> = None;
    let mut boundary_slots: Vec<Option<String>> = vec![None; cat.boundary_pairs.len()];

    for raw in raw_tags {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(spec) = cat.main_tones.iter().find(|t| t.id == trimmed) {
            if main_tone.is_none() {
                main_tone = Some(spec.id.clone());
            }
            continue;
        }
        for (idx, pair) in cat.boundary_pairs.iter().enumerate() {
            if trimmed == pair.left.id || trimmed == pair.right.id {
                if boundary_slots[idx].is_none() {
                    boundary_slots[idx] = Some(trimmed.to_string());
                }
                break;
            }
        }
    }

    let mut out = Vec::new();
    if let Some(m) = main_tone {
        out.push(m);
    }
    for slot in boundary_slots.into_iter().flatten() {
        out.push(slot);
    }
    out
}

fn apply_mechanic_flag(
    cfg: &mut PresetConfigOverrides,
    mechanic_key: &str,
    value: bool,
    force_overwrite: bool,
) {
    let slot = match mechanic_key {
        "allowPassTurn" => &mut cfg.allow_pass_turn,
        "randomMoodDice" => &mut cfg.random_mood_dice,
        "intuitiveFastReply" => &mut cfg.intuitive_fast_reply,
        "enableBoardTools" => &mut cfg.enable_whiteboard,
        "enablePrivateNotes" => &mut cfg.enable_private_notes,
        "enableSmartSelector" => &mut cfg.smart_turn_order,
        _ => return,
    };
    if force_overwrite {
        *slot = Some(value);
    } else {
        slot.get_or_insert(value);
    }
}

/// 依据实验标签目录中的 autoOn/autoOff/lockOff 规则补全并校验推荐对话开关。
pub fn reconcile_recommended_config(
    tags: &[String],
    raw: Option<PresetConfigOverrides>,
    has_secrets_or_clues: bool,
    has_board: bool,
) -> PresetConfigOverrides {
    let mut cfg = raw.unwrap_or_default();

    for tag in tags {
        if let Some(spec) = find_tag_spec(tag) {
            for key in &spec.auto_on {
                apply_mechanic_flag(&mut cfg, key, true, false);
            }
            for key in &spec.auto_off {
                apply_mechanic_flag(&mut cfg, key, false, false);
            }
        }
    }

    let mut out = PresetConfigOverrides {
        allow_pass_turn: Some(cfg.allow_pass_turn.unwrap_or(false)),
        random_mood_dice: Some(cfg.random_mood_dice.unwrap_or(false)),
        intuitive_fast_reply: Some(cfg.intuitive_fast_reply.unwrap_or(false)),
        enable_whiteboard: Some(
            cfg.enable_whiteboard
                .unwrap_or(has_board || has_secrets_or_clues),
        ),
        enable_private_notes: Some(cfg.enable_private_notes.unwrap_or(has_secrets_or_clues)),
        smart_turn_order: Some(cfg.smart_turn_order.unwrap_or(true)),
    };

    for tag in tags {
        if let Some(spec) = find_tag_spec(tag) {
            for key in &spec.lock_off {
                apply_mechanic_flag(&mut out, key, false, true);
            }
        }
    }

    out
}

pub fn build_prompt_redlines(tags: &[String]) -> String {
    let lines: Vec<&str> = tags
        .iter()
        .filter_map(|raw| find_tag_spec(raw))
        .map(|spec| spec.prompt_redline.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    lines.join("\n")
}

pub fn build_observer_calibration(tags: &[String]) -> String {
    if tags.is_empty() {
        return String::new();
    }
    let rules: Vec<&str> = tags
        .iter()
        .filter_map(|t| find_tag_spec(t))
        .map(|spec| spec.observer_calibration.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    if rules.is_empty() {
        format!("\n\n【本局实验标签】{}", tags.join(" · "))
    } else {
        format!(
            "\n\n【本局定调与评分校准（标签：{}）】\n{}",
            tags.join(" · "),
            rules.join("\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tag_catalog_loads_and_enforces_rules() {
        let cat = tag_catalog();
        assert_eq!(cat.main_tones.len(), 8);
        assert_eq!(cat.boundary_pairs.len(), 3);

        let normalized = normalize_tags(&[
            "悬疑推理".into(),
            "科幻推演".into(),
            "严防跑题".into(),
            "自由发散".into(),
            "无效标签".into(),
        ]);
        assert_eq!(normalized, vec!["悬疑推理", "严防跑题"]);

        let cfg = reconcile_recommended_config(
            &normalized,
            Some(PresetConfigOverrides {
                random_mood_dice: Some(true),
                ..Default::default()
            }),
            true,
            true,
        );
        assert_eq!(cfg.random_mood_dice, Some(false));
        assert_eq!(cfg.enable_private_notes, Some(true));
        assert_eq!(cfg.enable_whiteboard, Some(true));

        let redlines = build_prompt_redlines(&normalized);
        assert!(redlines.contains("【悬疑推理】"));
        assert!(redlines.contains("【严防跑题】"));
    }
}
