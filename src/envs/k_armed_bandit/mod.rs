pub mod non_stationary;
pub mod stationary;

pub trait KArmedBanditEnv<const K: usize> {
    fn new() -> Self;
    fn step(&mut self, a: usize) -> f32;
}
