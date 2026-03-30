use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    Inline,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MathSpan {
    pub range_id: String,
    #[serde(rename = "type")]
    pub node_type: String,
    pub from: usize,
    pub to: usize,
    pub snippet: String,
    pub is_block: bool,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSpan {
    pub from: usize,
    pub to: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderStyle {
    pub text_font: String,
    pub math_font: String,
    pub font_size_pt: f32,
    pub text_color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedMath {
    pub svg: String,
    pub width_pt: f32,
    pub height_pt: f32,
    pub baseline_shift_em: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderMathInput {
    pub id: String,
    pub snippet: String,
    pub display_mode: DisplayMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedMathBatchItem {
    pub id: String,
    pub svg: String,
    pub width_pt: f32,
    pub height_pt: f32,
    pub baseline_shift_em: Option<f32>,
}

impl RenderedMathBatchItem {
    pub fn from_rendered(id: String, rendered: RenderedMath) -> Self {
        Self {
            id,
            svg: rendered.svg,
            width_pt: rendered.width_pt,
            height_pt: rendered.height_pt,
            baseline_shift_em: rendered.baseline_shift_em,
        }
    }

    pub fn into_rendered(self) -> RenderedMath {
        RenderedMath {
            svg: self.svg,
            width_pt: self.width_pt,
            height_pt: self.height_pt,
            baseline_shift_em: self.baseline_shift_em,
        }
    }
}
