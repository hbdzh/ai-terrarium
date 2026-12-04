use std::collections::{HashMap, HashSet};
use std::time::Duration;

use chrono::Utc;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DEFAULT_USD_TO_CNY: f64 = 7.25;

pub const DEEPSEEK_PRICING_URL: &str = "https://api-docs.deepseek.com/zh-cn/quick_start/pricing/";
pub const ALIYUN_PRICING_URL: &str = "https://help.aliyun.com/zh/model-studio/model-pricing";
pub const ZHIPU_PRICING_URL: &str = "https://docs.bigmodel.cn/cn/guide/start/pricing.md";
pub const OPENROUTER_MODELS_URL: &str = "https://openrouter.ai/api/v1/models";
pub const EXCHANGE_RATE_URL: &str = "https://open.er-api.com/v6/latest/USD";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModelPriceEntry {
    pub model_id: String,
    pub provider: String,
    pub currency: String,
    pub input_per_million: f64,
    pub output_per_million: f64,
    pub source_label: String,
    #[serde(default)]
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PricingSourceStatus {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub count: usize,
    pub url: String,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PricingCatalog {
    pub entries: Vec<ModelPriceEntry>,
    #[serde(default)]
    pub custom_overrides: Vec<ModelPriceEntry>,
    pub usd_to_cny: f64,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub sources: Vec<PricingSourceStatus>,
}

impl Default for PricingCatalog {
    fn default() -> Self {
        Self {
            entries: builtin_fallback_entries(),
            custom_overrides: Vec::new(),
            usd_to_cny: DEFAULT_USD_TO_CNY,
            updated_at: None,
            sources: Vec::new(),
        }
    }
}

pub fn builtin_fallback_entries() -> Vec<ModelPriceEntry> {
    let items = [
        ("deepseek-flash", "deepseek", "CNY", 2.0, 8.0),
        ("deepseek-v4-pro", "deepseek", "CNY", 9.0, 27.0),
        ("qwen3.6-plus", "dashscope", "CNY", 2.0, 12.0),
        ("qwen3.8-max", "dashscope", "CNY", 12.0, 36.0),
        ("qwen3.8-flash", "dashscope", "CNY", 0.8, 2.7),
        ("qwen4-max", "dashscope", "CNY", 10.0, 30.0),
        ("glm-5.3", "zhipu", "CNY", 8.0, 28.0),
        ("glm-5.3-flash", "zhipu", "CNY", 0.8, 2.8),
        ("glm-5.2", "zhipu", "CNY", 8.0, 28.0),
        ("kimi-k3.1-pro", "moonshot", "CNY", 4.0, 16.0),
        ("kimi-k3", "moonshot", "CNY", 2.0, 8.0),
        ("kimi-k2.5", "moonshot", "CNY", 4.0, 16.0),
        ("doubao-seed-2-1-pro-260915", "volces", "CNY", 3.2, 16.0),
        ("doubao-seed-2-1-lite-260915", "volces", "CNY", 0.6, 2.4),
        ("doubao-seed-evolving", "volces", "CNY", 2.0, 8.0),
        ("gpt-6.2-sol", "openai", "USD", 2.0, 10.0),
        ("gpt-6.2-astra", "openai", "USD", 8.0, 40.0),
        ("gpt-6-luna", "openai", "USD", 0.1, 0.5),
        ("gemini-4-hydrogen", "gemini", "USD", 1.5, 7.5),
        ("gemini-4-neon", "gemini", "USD", 3.0, 15.0),
        ("gemini-4-carbon", "gemini", "USD", 4.0, 20.0),
        ("gemini-3.8-flash", "gemini", "USD", 0.3, 1.5),
        ("minimax-m3.1-flash", "minimax", "CNY", 1.0, 4.0),
        ("minimax-m3", "minimax", "CNY", 2.1, 8.4),
        ("claude-sonnet-5.5", "anthropic", "USD", 2.0, 10.0),
    ];

    items
        .into_iter()
        .map(|(id, provider, currency, input, output)| ModelPriceEntry {
            model_id: id.to_string(),
            provider: provider.to_string(),
            currency: currency.to_string(),
            input_per_million: input,
            output_per_million: output,
            source_label: "内置参考".to_string(),
            source_url: None,
        })
        .collect()
}

fn strip_html_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => {
                in_tag = false;
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
        .replace("&quot;", "\"");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_tag_blocks<'a>(src: &'a str, tag: &str) -> Vec<&'a str> {
    let open_prefix = format!("<{tag}");
    let close_tag = format!("</{tag}>");
    let lower = src.to_ascii_lowercase();
    let mut blocks = Vec::new();
    let mut pos = 0usize;

    while let Some(rel_start) = lower[pos..].find(&open_prefix) {
        let start = pos + rel_start;
        // Verify tag boundary after `<tag`
        let after = start + open_prefix.len();
        if let Some(next_b) = lower.as_bytes().get(after) {
            if !matches!(next_b, b'>' | b' ' | b'\t' | b'\r' | b'\n' | b'/') {
                pos = after;
                continue;
            }
        }
        let Some(rel_end) = lower[start..].find(&close_tag) else {
            break;
        };
        let end = start + rel_end + close_tag.len();
        blocks.push(&src[start..end]);
        pos = end;
    }

    blocks
}

fn extract_table_cells(row_html: &str) -> Vec<String> {
    let lower = row_html.to_ascii_lowercase();
    let mut cells = Vec::new();
    let mut pos = 0usize;

    while pos < lower.len() {
        let td_pos = lower[pos..].find("<td");
        let th_pos = lower[pos..].find("<th");
        let (rel_start, is_th) = match (td_pos, th_pos) {
            (Some(a), Some(b)) => {
                if a <= b {
                    (a, false)
                } else {
                    (b, true)
                }
            }
            (Some(a), None) => (a, false),
            (None, Some(b)) => (b, true),
            (None, None) => break,
        };
        let start = pos + rel_start;
        let Some(rel_gt) = lower[start..].find('>') else {
            break;
        };
        let content_start = start + rel_gt + 1;
        let close_tag = if is_th { "</th>" } else { "</td>" };
        let Some(rel_close) = lower[content_start..].find(close_tag) else {
            break;
        };
        let content_end = content_start + rel_close;
        cells.push(strip_html_tags(&row_html[content_start..content_end]));
        pos = content_end + close_tag.len();
    }

    cells
}

fn parse_first_number(text: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            let mut has_dot = false;
            while i < bytes.len() {
                if bytes[i].is_ascii_digit() {
                    i += 1;
                } else if bytes[i] == b'.' && !has_dot && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
                    has_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            if let Ok(val) = text[start..i].parse::<f64>() {
                return Some(val);
            }
        }
        i += 1;
    }
    None
}

fn is_valid_model_id_token(tok: &str) -> bool {
    let lower = tok.to_ascii_lowercase();
    if tok.len() < 3 || tok.len() > 80 {
        return false;
    }
    let has_known_prefix = lower.starts_with("qwen")
        || lower.starts_with("qwq")
        || lower.starts_with("qvq")
        || lower.starts_with("deepseek")
        || lower.starts_with("glm")
        || lower.starts_with("kimi")
        || lower.starts_with("moonshot")
        || lower.starts_with("minimax")
        || lower.starts_with("doubao");
    has_known_prefix
        && tok
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '/'))
}

pub fn parse_deepseek_pricing_html(html: &str) -> Vec<ModelPriceEntry> {
    let tables = extract_tag_blocks(html, "table");
    let Some(first_table) = tables.first() else {
        return Vec::new();
    };
    let rows: Vec<Vec<String>> = extract_tag_blocks(first_table, "tr")
        .into_iter()
        .map(extract_table_cells)
        .filter(|r| !r.is_empty())
        .collect();

    let Some(header) = rows.first() else {
        return Vec::new();
    };
    let model_ids: Vec<String> = header
        .iter()
        .skip(1)
        .filter_map(|cell| {
            let tok = cell.split_whitespace().next().unwrap_or("").trim();
            if is_valid_model_id_token(tok) {
                Some(tok.to_ascii_lowercase())
            } else {
                None
            }
        })
        .collect();

    if model_ids.is_empty() {
        return Vec::new();
    }

    let mut inputs = vec![None; model_ids.len()];
    let mut outputs = vec![None; model_ids.len()];

    let mut i = 1usize;
    while i < rows.len() {
        let row = &rows[i];
        let joined = row.join(" ");
        let is_miss_input = joined.contains("缓存未命中") || joined.contains("CACHE MISS");
        let is_output = joined.contains("输出") || joined.contains("OUTPUT TOKENS");

        if is_miss_input || is_output {
            // Prefer the peak / standard list price row right below when available
            let target_row = if i + 1 < rows.len() {
                let next_joined = rows[i + 1].join(" ");
                if next_joined.contains("高峰") || next_joined.contains("PEAK") {
                    &rows[i + 1]
                } else {
                    row
                }
            } else {
                row
            };

            let nums: Vec<f64> = target_row
                .iter()
                .filter(|c| c.contains('元') || c.contains('$'))
                .filter_map(|c| parse_first_number(c))
                .collect();

            if nums.len() >= model_ids.len() {
                for (idx, val) in nums.into_iter().take(model_ids.len()).enumerate() {
                    if is_miss_input {
                        inputs[idx] = Some(val);
                    } else if is_output {
                        outputs[idx] = Some(val);
                    }
                }
            }
        }
        i += 1;
    }

    let mut out = Vec::new();
    for (idx, model_id) in model_ids.into_iter().enumerate() {
        if let (Some(inp), Some(outp)) = (inputs[idx], outputs[idx]) {
            out.push(ModelPriceEntry {
                model_id,
                provider: "deepseek".to_string(),
                currency: "CNY".to_string(),
                input_per_million: inp,
                output_per_million: outp,
                source_label: "DeepSeek 官网".to_string(),
                source_url: Some(DEEPSEEK_PRICING_URL.to_string()),
            });
        }
    }
    out
}

fn extract_ice_props_content(html: &str) -> Option<String> {
    let marker = "window.__ICE_PAGE_PROPS__=";
    let start = html.find(marker)? + marker.len();
    let rest = &html[start..];
    let end = rest.find(";</script>").or_else(|| rest.find("</script>"))?;
    let json_slice = rest[..end].trim().trim_end_matches(';');
    let val: Value = serde_json::from_str(json_slice).ok()?;
    val.pointer("/docDetailData/storeData/data/content")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

pub fn parse_aliyun_pricing_html(html: &str) -> Vec<ModelPriceEntry> {
    let content = extract_ice_props_content(html).unwrap_or_else(|| html.to_string());
    let tables = extract_tag_blocks(&content, "table");

    let mut seen: HashSet<String> = HashSet::new();
    let mut entries = Vec::new();

    for table in tables {
        let rows = extract_tag_blocks(table, "tr");
        if rows.len() < 2 {
            continue;
        }
        let header = extract_table_cells(rows[0]);
        let header_joined = header.join(" ");
        if !header_joined.contains("输入单价") || !header_joined.contains("输出单价") {
            continue;
        }

        let deploy_col = header.iter().position(|h| h.contains("服务部署范围"));

        for row_html in rows.into_iter().skip(1) {
            let cells = extract_table_cells(row_html);
            if cells.len() < 3 {
                continue;
            }
            if let Some(d_idx) = deploy_col {
                if let Some(region) = cells.get(d_idx) {
                    if region.contains("美国") || region.contains("国际") || region.contains("弗吉尼亚") {
                        continue;
                    }
                }
            }

            let raw_model = cells[0].split_whitespace().next().unwrap_or("").trim();
            let model_id = raw_model.to_ascii_lowercase();
            if !is_valid_model_id_token(&model_id) || seen.contains(&model_id) {
                continue;
            }

            // Skip higher tiered context pricing rows (`256K<Token`, `128K<Token`, `32K<Token`, `1M<Token`)
            let is_higher_tier = cells.iter().any(|c| {
                let compact = c.replace(' ', "");
                compact.contains("32K<")
                    || compact.contains("128K<")
                    || compact.contains("256K<")
                    || compact.contains("1M<")
                    || compact.contains("32k<")
                    || compact.contains("128k<")
                    || compact.contains("256k<")
            });
            if is_higher_tier {
                continue;
            }

            let yuan_prices: Vec<f64> = cells
                .iter()
                .filter(|c| c.contains('元'))
                .filter_map(|c| parse_first_number(c))
                .collect();

            if yuan_prices.len() >= 2 {
                seen.insert(model_id.clone());
                entries.push(ModelPriceEntry {
                    model_id,
                    provider: "dashscope".to_string(),
                    currency: "CNY".to_string(),
                    input_per_million: yuan_prices[0],
                    output_per_million: yuan_prices[1],
                    source_label: "阿里云百炼官网".to_string(),
                    source_url: Some(ALIYUN_PRICING_URL.to_string()),
                });
            }
        }
    }

    entries
}

pub fn parse_zhipu_pricing_md(md: &str) -> Vec<ModelPriceEntry> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut entries = Vec::new();
    let mut input_col: Option<usize> = None;
    let mut output_col: Option<usize> = None;

    for raw_line in md.lines() {
        let trimmed = raw_line.trim();
        let cleaned = trimmed.trim_start_matches('>').trim();
        if !cleaned.starts_with('|') {
            if cleaned.is_empty() || cleaned.starts_with('#') {
                input_col = None;
                output_col = None;
            }
            continue;
        }
        let cells: Vec<String> = cleaned
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        if cells.len() < 4 {
            continue;
        }
        if cells.iter().all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')) {
            continue;
        }

        if cells.iter().any(|c| c.contains("模型名称")) {
            input_col = cells.iter().position(|c| c.contains("输入单价"));
            output_col = cells.iter().position(|c| c.contains("输出单价"));
            continue;
        }

        let (Some(in_idx), Some(out_idx)) = (input_col, output_col) else {
            continue;
        };
        if cells.len() <= in_idx.max(out_idx) {
            continue;
        }

        let model_tok = cells[0].split_whitespace().next().unwrap_or("").trim();
        let model_id = model_tok.to_ascii_lowercase();
        if !is_valid_model_id_token(&model_id) || seen.contains(&model_id) {
            continue;
        }

        // Skip non-base context tiers like "输入长度 ≥32K"
        if cells.iter().any(|c| c.contains("≥32K") || c.contains(">=32K") || c.contains(">32K")) {
            continue;
        }

        let Some(inp) = parse_first_number(&cells[in_idx]) else {
            continue;
        };
        let Some(outp) = parse_first_number(&cells[out_idx]) else {
            continue;
        };

        seen.insert(model_id.clone());
        entries.push(ModelPriceEntry {
            model_id,
            provider: "zhipu".to_string(),
            currency: "CNY".to_string(),
            input_per_million: inp,
            output_per_million: outp,
            source_label: "智谱清言官网".to_string(),
            source_url: Some(ZHIPU_PRICING_URL.to_string()),
        });
    }

    entries
}

fn parse_json_price_per_token(val: Option<&Value>) -> Option<f64> {
    let v = val?;
    if let Some(n) = v.as_f64() {
        return Some(n);
    }
    v.as_str()?.trim().parse::<f64>().ok()
}

pub fn parse_openrouter_models_json(json_str: &str) -> Vec<ModelPriceEntry> {
    let Ok(val) = serde_json::from_str::<Value>(json_str) else {
        return Vec::new();
    };
    let Some(arr) = val.get("data").and_then(|v| v.as_array()) else {
        return Vec::new();
    };

    let mut entries = Vec::new();
    for item in arr {
        let Some(id) = item.get("id").and_then(|v| v.as_str()).map(str::trim) else {
            continue;
        };
        if id.is_empty() {
            continue;
        }
        let Some(pricing) = item.get("pricing") else {
            continue;
        };
        let Some(prompt_per_tok) = parse_json_price_per_token(pricing.get("prompt")) else {
            continue;
        };
        let Some(comp_per_tok) = parse_json_price_per_token(pricing.get("completion")) else {
            continue;
        };
        if prompt_per_tok < 0.0 || comp_per_tok < 0.0 {
            continue;
        }

        entries.push(ModelPriceEntry {
            model_id: id.to_ascii_lowercase(),
            provider: "openrouter".to_string(),
            currency: "USD".to_string(),
            input_per_million: (prompt_per_tok * 1_000_000.0 * 10_000.0).round() / 10_000.0,
            output_per_million: (comp_per_tok * 1_000_000.0 * 10_000.0).round() / 10_000.0,
            source_label: "OpenRouter 实时".to_string(),
            source_url: Some(OPENROUTER_MODELS_URL.to_string()),
        });
    }
    entries
}

pub fn parse_exchange_rate_json(json_str: &str) -> Option<f64> {
    let val: Value = serde_json::from_str(json_str).ok()?;
    let rate = val.pointer("/rates/CNY").and_then(|v| v.as_f64())?;
    if rate > 1.0 && rate < 50.0 {
        Some(rate)
    } else {
        None
    }
}

async fn fetch_text(client: &Client, url: &str) -> Result<String, String> {
    let resp = client
        .get(url)
        .timeout(Duration::from_secs(12))
        .header("User-Agent", concat!("AITerrarium/", env!("CARGO_PKG_VERSION")))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("HTTP {}", status.as_u16()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

pub async fn fetch_live_pricing(client: &Client, custom_overrides: Vec<ModelPriceEntry>) -> PricingCatalog {
    let (ds_res, ali_res, zp_res, or_res, fx_res) = tokio::join!(
        fetch_text(client, DEEPSEEK_PRICING_URL),
        fetch_text(client, ALIYUN_PRICING_URL),
        fetch_text(client, ZHIPU_PRICING_URL),
        fetch_text(client, OPENROUTER_MODELS_URL),
        fetch_text(client, EXCHANGE_RATE_URL),
    );

    let mut sources = Vec::new();
    let mut merged: HashMap<String, ModelPriceEntry> = HashMap::new();

    // 1. Built-in baseline lowest priority
    for entry in builtin_fallback_entries() {
        merged.insert(entry.model_id.to_ascii_lowercase(), entry);
    }

    // 2. OpenRouter live JSON (global models + bare aliases for non-variant IDs)
    match or_res {
        Ok(body) => {
            let parsed = parse_openrouter_models_json(&body);
            let count = parsed.len();
            for entry in parsed {
                let full_key = entry.model_id.to_ascii_lowercase();
                if let Some((_, bare)) = full_key.split_once('/') {
                    if !bare.contains(':') {
                        let mut bare_entry = entry.clone();
                        bare_entry.model_id = bare.to_string();
                        merged.insert(bare.to_string(), bare_entry);
                    }
                }
                merged.insert(full_key, entry);
            }
            sources.push(PricingSourceStatus {
                id: "openrouter".to_string(),
                name: "OpenRouter API".to_string(),
                ok: count > 0,
                count,
                url: OPENROUTER_MODELS_URL.to_string(),
                error: if count == 0 {
                    Some("未解析到模型定价".to_string())
                } else {
                    None
                },
            });
        }
        Err(err) => {
            sources.push(PricingSourceStatus {
                id: "openrouter".to_string(),
                name: "OpenRouter API".to_string(),
                ok: false,
                count: 0,
                url: OPENROUTER_MODELS_URL.to_string(),
                error: Some(err),
            });
        }
    }

    // 3. Direct official CN sites override OpenRouter for their native models
    match zp_res {
        Ok(body) => {
            let parsed = parse_zhipu_pricing_md(&body);
            let count = parsed.len();
            for entry in parsed {
                merged.insert(entry.model_id.to_ascii_lowercase(), entry);
            }
            sources.push(PricingSourceStatus {
                id: "zhipu".to_string(),
                name: "智谱清言官网".to_string(),
                ok: count > 0,
                count,
                url: ZHIPU_PRICING_URL.to_string(),
                error: if count == 0 {
                    Some("未解析到价格表".to_string())
                } else {
                    None
                },
            });
        }
        Err(err) => {
            sources.push(PricingSourceStatus {
                id: "zhipu".to_string(),
                name: "智谱清言官网".to_string(),
                ok: false,
                count: 0,
                url: ZHIPU_PRICING_URL.to_string(),
                error: Some(err),
            });
        }
    }

    match ali_res {
        Ok(body) => {
            let parsed = parse_aliyun_pricing_html(&body);
            let count = parsed.len();
            for entry in parsed {
                merged.insert(entry.model_id.to_ascii_lowercase(), entry);
            }
            sources.push(PricingSourceStatus {
                id: "dashscope".to_string(),
                name: "阿里云百炼官网".to_string(),
                ok: count > 0,
                count,
                url: ALIYUN_PRICING_URL.to_string(),
                error: if count == 0 {
                    Some("未解析到价格表".to_string())
                } else {
                    None
                },
            });
        }
        Err(err) => {
            sources.push(PricingSourceStatus {
                id: "dashscope".to_string(),
                name: "阿里云百炼官网".to_string(),
                ok: false,
                count: 0,
                url: ALIYUN_PRICING_URL.to_string(),
                error: Some(err),
            });
        }
    }

    match ds_res {
        Ok(body) => {
            let parsed = parse_deepseek_pricing_html(&body);
            let count = parsed.len();
            for entry in parsed {
                merged.insert(entry.model_id.to_ascii_lowercase(), entry);
            }
            sources.push(PricingSourceStatus {
                id: "deepseek".to_string(),
                name: "DeepSeek 官网".to_string(),
                ok: count > 0,
                count,
                url: DEEPSEEK_PRICING_URL.to_string(),
                error: if count == 0 {
                    Some("未解析到价格表".to_string())
                } else {
                    None
                },
            });
        }
        Err(err) => {
            sources.push(PricingSourceStatus {
                id: "deepseek".to_string(),
                name: "DeepSeek 官网".to_string(),
                ok: false,
                count: 0,
                url: DEEPSEEK_PRICING_URL.to_string(),
                error: Some(err),
            });
        }
    }

    let usd_to_cny = match fx_res {
        Ok(body) => {
            let rate = parse_exchange_rate_json(&body);
            sources.push(PricingSourceStatus {
                id: "fx".to_string(),
                name: "实时汇率 (USD/CNY)".to_string(),
                ok: rate.is_some(),
                count: usize::from(rate.is_some()),
                url: EXCHANGE_RATE_URL.to_string(),
                error: if rate.is_none() {
                    Some("未解析到 CNY 汇率".to_string())
                } else {
                    None
                },
            });
            rate.unwrap_or(DEFAULT_USD_TO_CNY)
        }
        Err(err) => {
            sources.push(PricingSourceStatus {
                id: "fx".to_string(),
                name: "实时汇率 (USD/CNY)".to_string(),
                ok: false,
                count: 0,
                url: EXCHANGE_RATE_URL.to_string(),
                error: Some(err),
            });
            DEFAULT_USD_TO_CNY
        }
    };

    let mut entries: Vec<ModelPriceEntry> = merged.into_values().collect();
    entries.sort_by(|a, b| a.model_id.cmp(&b.model_id));

    PricingCatalog {
        entries,
        custom_overrides,
        usd_to_cny,
        updated_at: Some(Utc::now().to_rfc3339()),
        sources,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_deepseek_pricing_html() {
        let sample = r#"
        <table>
          <tr><td>模型</td><td>deepseek-flash (1)</td><td>deepseek-v4-pro</td></tr>
          <tr><td rowspan="2">百万tokens输入（缓存未命中）</td><td>空闲时段</td><td>1元</td><td>4.5元</td></tr>
          <tr><td>高峰时段</td><td>2元</td><td>9.0元</td></tr>
          <tr><td rowspan="2">百万tokens输出</td><td>空闲时段</td><td>4元</td><td>13.5元</td></tr>
          <tr><td>高峰时段</td><td>8元</td><td>27.0元</td></tr>
        </table>
        "#;
        let parsed = parse_deepseek_pricing_html(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].model_id, "deepseek-flash");
        assert_eq!(parsed[0].input_per_million, 2.0);
        assert_eq!(parsed[0].output_per_million, 8.0);
        assert_eq!(parsed[1].model_id, "deepseek-v4-pro");
        assert_eq!(parsed[1].input_per_million, 9.0);
        assert_eq!(parsed[1].output_per_million, 27.0);
    }

    #[test]
    fn test_parse_aliyun_pricing_html() {
        let sample = r#"
        <table>
          <tr><th>模型 ID（Model ID）</th><th>服务部署范围</th><th>单次请求的输入 Token 数</th><th>输入单价（每百万 Token）</th><th>输出单价（每百万 Token）</th></tr>
          <tr><td>qwen3.8-max Batch 调用</td><td>美国</td><td>0&lt;Token≤1M</td><td>14.988 元</td><td>44.965 元</td></tr>
          <tr><td>qwen3.8-max 上下文缓存</td><td>全球</td><td>0&lt;Token≤1M</td><td>12 元</td><td>36 元</td></tr>
          <tr><td>qwen3.6-plus 当前能力等同于 qwen3.6-plus-2026-04-02</td><td>全球</td><td>0&lt;Token≤256K</td><td>2 元</td><td>12 元</td></tr>
          <tr><td>qwen3.6-plus</td><td>全球</td><td>256K&lt;Token≤1M</td><td>4 元</td><td>24 元</td></tr>
          <tr><td>qwen3.8-flash</td><td>全球</td><td>0&lt;Token≤1M</td><td>0.8 元</td><td>2.7 元</td></tr>
        </table>
        "#;
        let parsed = parse_aliyun_pricing_html(sample);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].model_id, "qwen3.8-max");
        assert_eq!(parsed[0].input_per_million, 12.0);
        assert_eq!(parsed[0].output_per_million, 36.0);
        assert_eq!(parsed[1].model_id, "qwen3.6-plus");
        assert_eq!(parsed[1].input_per_million, 2.0);
        assert_eq!(parsed[1].output_per_million, 12.0);
        assert_eq!(parsed[2].model_id, "qwen3.8-flash");
        assert_eq!(parsed[2].input_per_million, 0.8);
        assert_eq!(parsed[2].output_per_million, 2.7);
    }

    #[test]
    fn test_parse_zhipu_pricing_md() {
        let sample = r#"
| 模型名称 | 上下文 | 输入单价（元/百万 Tokens） | 输出单价（元/百万 Tokens） | 缓存命中（元/百万 Tokens） |
| - | - | - | - | - |
| GLM-5.3 | 1M | 8 | 28 | 2 |
| GLM-5.3-Flash | 1M | 0.8 | 2.8 | 0.23 |
| GLM-5.1 | 输入长度 [0, 32K) | 6 | 24 | 1.3 |
| GLM-5.1 | 输入长度 ≥32K | 8 | 28 | 2 |
        "#;
        let parsed = parse_zhipu_pricing_md(sample);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].model_id, "glm-5.3");
        assert_eq!(parsed[0].input_per_million, 8.0);
        assert_eq!(parsed[0].output_per_million, 28.0);
        assert_eq!(parsed[1].model_id, "glm-5.3-flash");
        assert_eq!(parsed[1].input_per_million, 0.8);
        assert_eq!(parsed[2].model_id, "glm-5.1");
        assert_eq!(parsed[2].input_per_million, 6.0);
    }

    #[test]
    fn test_parse_openrouter_models_json_and_exchange_rate() {
        let or_json = r#"{"data":[{"id":"openai/gpt-6.2-sol","pricing":{"prompt":"0.000002","completion":"0.00001"}}]}"#;
        let parsed = parse_openrouter_models_json(or_json);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].model_id, "openai/gpt-6.2-sol");
        assert_eq!(parsed[0].input_per_million, 2.0);
        assert_eq!(parsed[0].output_per_million, 10.0);

        let fx_json = r#"{"result":"success","rates":{"CNY":7.2345}}"#;
        assert_eq!(parse_exchange_rate_json(fx_json), Some(7.2345));
    }
}
