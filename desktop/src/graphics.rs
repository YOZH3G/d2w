//! Небольшие растровые слои панели. Построение графиков не зависит от частоты анимации.
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
type Color = [u8; 3];
fn colors(light: bool) -> [Color; 3] {
    if light {
        [[232, 71, 15], [29, 107, 71], [205, 198, 181]]
    } else {
        [[255, 106, 51], [92, 196, 147], [65, 68, 55]]
    }
}
mod plot;
pub mod telegram;
pub mod wave;
pub use plot::{Plot, Series, ceiling};
