use pathfinding::prelude::*;
use rand::{RngExt as _, SeedableRng as _, seq::SliceRandom as _};
use rand_xorshift::XorShiftRng;
use std::collections::HashMap;

#[test]
fn negative_weights_shortest_path() {
    let successors = |&n: &u32| match n {
        0 => vec![(1, 1), (2, 2)],
        1 => vec![(3, 10)],
        2 => vec![(1, -5)],
        _ => vec![],
    };

    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 3),
        Ok(Some((vec![0, 2, 1, 3], 7)))
    );

    let all = bellman_ford_all(&0, successors).unwrap();
    assert_eq!(all.len(), 3);
    assert!(!all.contains_key(&0));
    assert_eq!(all[&1], (2, -3));
    assert_eq!(all[&2], (0, 2));
    assert_eq!(all[&3], (1, 7));
    assert_eq!(build_path(&3, &all), vec![0, 2, 1, 3]);
}

#[test]
fn negative_total_cost_and_start_as_goal() {
    let successors = |&n: &u32| match n {
        0 => vec![(1, -2)],
        1 => vec![(2, -3)],
        _ => vec![],
    };

    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 2),
        Ok(Some((vec![0, 1, 2], -5)))
    );

    // Even when `start` satisfies `success`, a reachable goal with a lower (negative) cost must be
    // preferred over stopping at `start` with cost 0.
    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 0 || n == 2),
        Ok(Some((vec![0, 1, 2], -5)))
    );
}

#[test]
fn multiple_goal_picks_cheapest() {
    let successors = |&n: &u32| match n {
        0 => vec![(1, 10), (2, 1)],
        2 => vec![(3, 1)],
        3 => vec![(4, 1)],
        _ => vec![],
    };

    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 1 || n == 4),
        Ok(Some((vec![0, 2, 3, 4], 3)))
    );
}

#[test]
fn single_node_and_unreachable_goal() {
    let empty = |_: &u32| Vec::<(u32, i32)>::new();
    assert_eq!(bellman_ford(&0, empty, |&n| n == 0), Ok(Some((vec![0], 0))));
    assert_eq!(bellman_ford(&0, empty, |&n| n == 1), Ok(None));
    assert_eq!(bellman_ford_all(&0, empty), Ok(HashMap::new()));

    // Positive-weight cycle with unreachable target must terminate with Ok(None).
    let positive_cycle = |&n: &u32| match n {
        0 => vec![(1, 2)],
        1 => vec![(0, 3)],
        _ => vec![],
    };
    assert_eq!(bellman_ford(&0, positive_cycle, |&n| n == 99), Ok(None));
}

#[test]
fn negative_self_loop() {
    // Self-loop on start.
    assert_eq!(
        bellman_ford(&0, |_| vec![(0, -1)], |&n| n == 0),
        Err(BellmanFordError::NegativeCycle)
    );
    assert_eq!(
        bellman_ford_all(&0, |_| vec![(0, -1)]),
        Err(BellmanFordError::NegativeCycle)
    );

    // Self-loop on a reachable non-start node.
    let successors = |&n: &u32| match n {
        0 => vec![(1, 5)],
        1 => vec![(1, -1)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 1),
        Err(BellmanFordError::NegativeCycle)
    );
}

#[test]
fn negative_cycle_reachable_vs_unreachable() {
    // Negative cycle on a side branch reachable from start, even though node 1 is directly
    // reachable without entering the cycle.
    let side_branch = |&n: &u32| match n {
        0 => vec![(1, 1), (2, 1)],
        2 => vec![(3, -2)],
        3 => vec![(2, 1)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, side_branch, |&n| n == 1),
        Err(BellmanFordError::NegativeCycle)
    );
    assert_eq!(
        bellman_ford_all(&0, side_branch),
        Err(BellmanFordError::NegativeCycle)
    );

    // Disconnected negative cycle (2 <-> 3) is unreachable from 0, so it must not error.
    let unreachable_cycle = |&n: &u32| match n {
        0 => vec![(1, 2)],
        2 => vec![(3, -1)],
        3 => vec![(2, -1)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, unreachable_cycle, |&n| n == 1),
        Ok(Some((vec![0, 1], 2)))
    );
}

#[test]
fn cost_overflow_during_relaxation() {
    // Detour 0 -> 1 -> 2 overflows i8 (100 + 100 = 200), which must be reported as overflow
    // rather than wrapping or panicking.
    let successors = |&n: &u32| match n {
        0 => vec![(1, 100i8), (2, 5)],
        1 => vec![(2, 100)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 2),
        Err(BellmanFordError::CostOverflow)
    );
    assert_eq!(
        bellman_ford_all(&0, successors),
        Err(BellmanFordError::CostOverflow)
    );
}

#[test]
fn cost_overflow_in_final_cycle_check() {
    // A single i8::MIN self-loop relaxes 0 -> -128 in the first pass, then overflows in the
    // final cycle check (-128 + -128).
    let successors = |_: &u32| vec![(0, i8::MIN)];
    assert_eq!(
        bellman_ford_all(&0, successors),
        Err(BellmanFordError::CostOverflow)
    );
    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 0),
        Err(BellmanFordError::CostOverflow)
    );
}

#[test]
fn zero_weight_cycles_do_not_error() {
    // Zero-weight self-loop.
    let self_loop = |&n: &u32| match n {
        0 => vec![(0, 0), (1, 2)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, self_loop, |&n| n == 1),
        Ok(Some((vec![0, 1], 2)))
    );

    // Multi-node cycle whose positive and negative edges sum to 0.
    let zero_cycle = |&n: &u32| match n {
        0 => vec![(1, 3)],
        1 => vec![(2, -3)],
        2 => vec![(0, 0), (3, 1)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, zero_cycle, |&n| n == 3),
        Ok(Some((vec![0, 1, 2, 3], 1)))
    );
}

#[test]
fn parallel_edges_pick_cheapest() {
    let successors = |&n: &u32| match n {
        0 => vec![(1, 10), (1, -2), (1, 5)],
        _ => vec![],
    };
    assert_eq!(
        bellman_ford(&0, successors, |&n| n == 1),
        Ok(Some((vec![0, 1], -2)))
    );
}

#[test]
fn yen_alternating_passes_worst_case() {
    // Force discovery indices 0..n directly from 0 via expensive edges, while the true shortest
    // path alternates high/low indices (0 -> n-1 -> 1 -> n-2 -> ...), maximizing forward/backward
    // pass transitions for Yen's optimization.
    for n in 2usize..=15 {
        let mut order = Vec::with_capacity(n);
        order.push(0);
        let (mut lo, mut hi) = (1, n - 1);
        while lo <= hi {
            order.push(hi);
            if lo < hi {
                order.push(lo);
            }
            lo += 1;
            hi -= 1;
        }

        let mut adj = vec![Vec::new(); n];
        for v in 1..n {
            adj[0].push((v, 10_000i32));
        }
        for w in order.windows(2) {
            adj[w[0]].push((w[1], -1i32));
        }

        let goal = *order.last().unwrap();
        let expected_cost = -i32::try_from(n - 1).unwrap();
        assert_eq!(
            bellman_ford(&0, |&u| adj[u].iter().copied(), |&u| u == goal),
            Ok(Some((order, expected_cost))),
            "failed for n = {n}"
        );
    }
}

#[test]
fn successors_called_once_per_reachable_node() {
    let mut calls = 0usize;
    let res = bellman_ford(
        &0usize,
        |&u| {
            calls += 1;
            if u < 20 { vec![(u + 1, -1i32)] } else { vec![] }
        },
        |&u| u == 20,
    );
    assert_eq!(res, Ok(Some(((0..=20).collect(), -20))));
    assert_eq!(calls, 21);
}

#[test]
fn matches_dijkstra_on_random_non_negative_graphs() {
    const SIZE: usize = 25;
    let mut rng = XorShiftRng::from_seed([
        3, 42, 93, 129, 1, 85, 72, 42, 84, 23, 95, 212, 253, 10, 4, 2,
    ]);
    let mut adj = vec![Vec::new(); SIZE];
    for edges in &mut adj {
        for b in 0..SIZE {
            if rng.random_ratio(1, 3) {
                edges.push((b, i32::from(rng.random::<u16>())));
            }
        }
    }

    for start in 0..SIZE {
        let all = bellman_ford_all(&start, |&u| adj[u].iter().copied()).unwrap();
        assert!(!all.contains_key(&start));

        for target in 0..SIZE {
            let bf = bellman_ford(&start, |&u| adj[u].iter().copied(), |&n| n == target).unwrap();
            let dj = dijkstra(&start, |&u| adj[u].iter().copied(), |&n| n == target);

            assert_eq!(bf.as_ref().map(|&(_, c)| c), dj.as_ref().map(|&(_, c)| c));
            if let Some((path, cost)) = bf {
                assert_eq!(path.first(), Some(&start));
                assert_eq!(path.last(), Some(&target));
                if start != target {
                    assert_eq!(all[&target].1, cost);
                    assert_eq!(build_path(&target, &all), path);
                }
            } else {
                assert!(!all.contains_key(&target));
            }
        }
    }
}

#[test]
fn matches_dp_on_random_negative_weight_dags() {
    const SIZE: usize = 40;
    let mut rng = XorShiftRng::from_seed([
        11, 22, 33, 44, 55, 66, 77, 88, 99, 10, 20, 30, 40, 50, 60, 70,
    ]);

    // Random topological order so node IDs and discovery order do not align.
    let mut topo: Vec<usize> = (0..SIZE).collect();
    topo.shuffle(&mut rng);

    let mut adj = vec![Vec::new(); SIZE];
    for i in 0..SIZE {
        for j in (i + 1)..SIZE {
            if rng.random_ratio(1, 4) {
                adj[topo[i]].push((topo[j], rng.random_range(-50i32..=50)));
            }
        }
    }

    let start = topo[0];
    // Reference shortest distances via topological DP.
    let mut expected: Vec<Option<i32>> = vec![None; SIZE];
    expected[start] = Some(0);
    for &u in &topo {
        if let Some(du) = expected[u] {
            for &(v, w) in &adj[u] {
                let cand = du + w;
                if expected[v].is_none_or(|dv| cand < dv) {
                    expected[v] = Some(cand);
                }
            }
        }
    }

    let all = bellman_ford_all(&start, |&u| adj[u].iter().copied()).unwrap();
    for (v, &exp) in expected.iter().enumerate().take(SIZE) {
        if v == start {
            assert!(!all.contains_key(&v));
            continue;
        }
        assert_eq!(all.get(&v).map(|&(_, c)| c), expected[v]);
        if let Some(exp_cost) = exp {
            let path = build_path(&v, &all);
            assert_eq!(path.first(), Some(&start));
            assert_eq!(path.last(), Some(&v));
            let walked: i32 = path
                .windows(2)
                .map(|w| adj[w[0]].iter().find(|&&(to, _)| to == w[1]).unwrap().1)
                .sum();
            assert_eq!(walked, exp_cost);
        }
    }
}
