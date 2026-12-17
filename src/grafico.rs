
use crate::nucleo::{assess, Place};
pub fn svg() -> String {
    let demo = assess(&Place::default());
    let mut bars = String::new();
    for (i, (cat, v)) in demo.categories.iter().enumerate() {
        let y = 70 + i * 64; let w = (*v as f64) * 4.6;
        bars.push_str(&format!(
            "<text x='30' y='{}' fill='#c7d7ea' font-family='sans-serif' font-size='17'>{}</text>\
             <rect x='190' y='{}' width='460' height='26' rx='13' fill='#1c2a44'/>\
             <rect x='190' y='{}' width='{:.0}' height='26' rx='13' fill='#7fb2e5'/>\
             <text x='665' y='{}' fill='#f4f6fb' font-family='sans-serif' font-size='17'>{}%</text>",
            y + 19, cat, y, y, w, y + 19, v));
    }
    format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 740 300' width='740' height='300'>\
        <rect width='740' height='300' rx='20' fill='#0b1220'/>\
        <text x='30' y='42' fill='#f4f6fb' font-family='sans-serif' font-size='22' font-weight='bold'>ARA 1171 — demo place by category</text>{}</svg>\n", bars)
}
