use rand::RngExt;
use rand_distr::{Distribution, Normal, StandardNormal};

use crate::envs::k_armed_bandit::KArmedBanditEnv;

pub struct StationaryBandit<const K: usize> {
    q: [f32; K],
}

impl<const K: usize> KArmedBanditEnv<K> for StationaryBandit<K> {
    fn new() -> Self {
        let mut rng = rand::rng();
        let q: [f32; K] = std::array::from_fn(|_| rng.sample::<f32, _>(StandardNormal));
        println!("Bandit q*(a) : {:?}", q);
        Self { q }
    }

    fn step(&mut self, a: usize) -> f32 {
        let normal = Normal::new(self.q[a], 1.0).unwrap();
        normal.sample(&mut rand::rng())
    }
}
