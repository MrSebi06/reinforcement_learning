use rand::RngExt;

use crate::envs::k_armed_bandit::KArmedBanditEnv;

pub fn incremental_sample_average<const K: usize, E: KArmedBanditEnv<K>>(
    env: &mut E,
    epsilon: f32,
) {
    let mut Q = [0f32; K];
    let mut N = [0usize; K];

    let mut r = rand::rng();
    for _ in 0..1000000 {
        let A = if r.random::<f32>() <= epsilon {
            r.random_range(..Q.len())
        } else {
            Q.iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.total_cmp(b))
                .map(|(i, _)| i)
                .unwrap()
        };
        let R = env.step(A);
        N[A] += 1;
        Q[A] += 1.0 / N[A] as f32 * (R - Q[A]);
    }
    println!("found Q(a) : {:?}", Q);
    println!("N(a) : {:?}", N);
}
