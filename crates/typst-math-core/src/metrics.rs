use once_cell::sync::Lazy;
use regex::Regex;

use crate::{RenderError, RenderedMath};

static SVG_TAG_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?s)<svg\b(?P<attrs>[^>]*)>").expect("valid svg regex"));
static WIDTH_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"\bwidth="([0-9.]+)(?:pt)?""#).expect("valid width regex"));
static HEIGHT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"\bheight="([0-9.]+)(?:pt)?""#).expect("valid height regex"));
static BASELINE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"href="yshift:([0-9.\-]+)""#).expect("valid baseline marker regex")
});
static BASELINE_ANCHOR_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?s)<a[^>]*href="yshift:[^"]*"[^>]*>.*?</a>"#)
        .expect("valid baseline anchor regex")
});

fn extract_dimension(attrs: &str, pattern: &Regex, name: &str) -> Result<f32, RenderError> {
    let captures = pattern
        .captures(attrs)
        .ok_or_else(|| RenderError::Svg(format!("missing SVG {name}")))?;
    let value = captures
        .get(1)
        .ok_or_else(|| RenderError::Svg(format!("missing SVG {name} capture")))?
        .as_str()
        .parse::<f32>()
        .map_err(|_| RenderError::Svg(format!("invalid SVG {name}")))?;
    Ok(value)
}

pub fn extract_rendered_math(svg: String) -> Result<RenderedMath, RenderError> {
    let attrs = SVG_TAG_RE
        .captures(&svg)
        .and_then(|captures| captures.name("attrs").map(|value| value.as_str().to_string()))
        .ok_or_else(|| RenderError::Svg("missing SVG root element".to_string()))?;

    let width_pt = extract_dimension(&attrs, &WIDTH_RE, "width")?;
    let height_pt = extract_dimension(&attrs, &HEIGHT_RE, "height")?;
    let baseline_shift_em = BASELINE_RE
        .captures(&svg)
        .and_then(|captures| captures.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok());
    let cleaned_svg = BASELINE_ANCHOR_RE.replace_all(&svg, "").into_owned();

    Ok(RenderedMath {
        svg: cleaned_svg,
        width_pt,
        height_pt,
        baseline_shift_em,
    })
}

#[cfg(test)]
mod tests {
    use super::extract_rendered_math;

    #[test]
    fn extracts_dimensions_and_baseline() {
        let rendered = extract_rendered_math(
            r#"<svg width="12pt" height="8pt"><a href="yshift:0.25"><rect/></a><g/></svg>"#
                .to_string(),
        )
        .unwrap();
        assert_eq!(rendered.width_pt, 12.0);
        assert_eq!(rendered.height_pt, 8.0);
        assert_eq!(rendered.baseline_shift_em, Some(0.25));
        assert!(!rendered.svg.contains("yshift:"));
    }
}
