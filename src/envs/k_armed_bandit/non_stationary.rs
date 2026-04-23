use rand::RngExt;
use rand_distr::{Distribution, Normal, StandardNormal};

use crate::envs::k_armed_bandit::KArmedBanditEnv;

pub struct NonStationaryBandit<const K: usize, const S: usize> {
    q: [f32; K],
    steps: usize,
}

impl<const K: usize, const S: usize> KArmedBanditEnv<K> for NonStationaryBandit<K, S> {
    fn new() -> Self {
        let mut rng = rand::rng();
        let q: [f32; K] = std::array::from_fn(|_| rng.sample::<f32, _>(StandardNormal));
        println!("Bandit q*(a) : {:?}", q);
        Self { q, steps: 0 }
    }

    fn step(&mut self, a: usize) -> f32 {
        self.steps += 1;
        if self.steps % S == 0 {
            let mut rng = rand::rng();
            let q: [f32; K] = std::array::from_fn(|_| rng.sample::<f32, _>(StandardNormal));
            self.q = q;
        }
        let normal = Normal::new(self.q[a], 1.0).unwrap();
        normal.sample(&mut rand::rng())
    }
}
