mod admin;
mod boxes_instant_config;
mod boxes_instant_draws;
mod box_instant_draw;
mod competitions;

pub use admin::*;
pub use boxes_instant_config::*;
pub use boxes_instant_draws::*;
pub use box_instant_draw::*;
pub use competitions::*;

fn get_vector_space(size: usize, element_size: usize) -> usize {
    // 4 bytes for the vector length
    4 + size * element_size
}
