//! Compute a shortest path using the [Bellman-Ford
//! algorithm](https://en.wikipedia.org/wiki/Bellman-Ford_algorithm).

use crate::FxIndexSet;
use num_traits::{CheckedAdd, Zero};
use std::collections::HashMap;
use std::hash::Hash;
use thiserror::Error;

/// Error returned by the Bellman-Ford algorithm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum BellmanFordError {
    /// A negative-weight cycle is reachable from the start node.
    #[error("a negative-weight cycle is reachable")]
    NegativeCycle,
    /// Adding edge costs overflowed the cost type.
    #[error("cost addition overflowed")]
    CostOverflow,
}

struct BellmanFordResult<N, C> {
    nodes: FxIndexSet<N>,
    dists: Vec<Option<C>>, // dist == None => unreachable.
    predecessors: Vec<usize>,
}

/// Compute a shortest path using the [Bellman-Ford
/// algorithm](https://en.wikipedia.org/wiki/Bellman-Ford_algorithm) with
/// [Yen(1970)](https://doi.org/10.1090/qam/253822)'s forward/backward pass optimization.
///
/// The shortest path starting from `start` up to a node for which `success` returns `true` is
/// computed and returned along with its total cost, in `Ok(Some(...))`. If no path can be found,
/// `Ok(None)` is returned.
///
/// - `start` is the starting node.
/// - `successors` returns a list of successors for a given node, along with the cost for moving
///   from the node to the successor. Costs may be negative.
/// - `success` checks whether the goal has been reached. It is not a node as some problems require
///   a dynamic solution instead of a fixed node.
///
/// The returned path comprises both the start and end node.
///
/// # Errors
///
/// - [`BellmanFordError::NegativeCycle`] if a negative-weight cycle is reachable from
///   `start` (even if it does not lie on a path to a goal node).
/// - [`BellmanFordError::CostOverflow`] if cost addition overflows `C`.
///
/// # Note
///
/// This algorithm traverses the entire subgraph reachable from `start`; therefore, the
/// reachable graph must be finite and every `successors` iterator must terminate.
///
/// This algorithm is specifically designed for graphs with negative costs. If all moving costs are
/// non-negative, then [Dijkstra](super::dijkstra)’s algorithm is a better choice.
///
/// # Examples
///
/// We search for the shortest path in a directed graph with negative edge weights.
/// The direct edge `0 -> 2` has cost 5, while going through node `1` (`0 -> 1 -> 2`)
/// has cost `4 + (-3) = 1`.
///
/// ```
/// use pathfinding::prelude::bellman_ford;
///
/// fn successors(&n: &u32) -> Vec<(u32, i32)> {
///     match n {
///         0 => vec![(1, 4), (2, 5)],
///         1 => vec![(2, -3), (3, 4)],
///         2 => vec![(3, 2)],
///         _ => vec![],
///     }
/// }
///
/// let result = bellman_ford(&0, successors, |&n| n == 3);
/// assert_eq!(result, Ok(Some((vec![0, 1, 2, 3], 3))));
/// ```
///
/// If a negative-weight cycle is reachable from `start`, [`BellmanFordError::NegativeCycle`] is returned.
///
/// ```
/// use pathfinding::prelude::{BellmanFordError, bellman_ford};
///
/// fn successors(&n: &u32) -> Vec<(u32, i32)> {
///     match n {
///         0 => vec![(1, 1)],
///         1 => vec![(2, -3)],
///         2 => vec![(1, 1)],
///         _ => vec![],
///     }
/// }
///
/// assert_eq!(bellman_ford(&0, successors, |&n| n == 2), Err(BellmanFordError::NegativeCycle));
/// ```
///
/// If adding edge costs overflows `C`, [`BellmanFordError::CostOverflow`] is returned.
///
/// ```
/// use pathfinding::prelude::{BellmanFordError, bellman_ford};
///
/// fn successors(&n: &u32) -> Vec<(u32, i8)> {
///     match n {
///         0 => vec![(1, 100), (2, 5)],
///         1 => vec![(2, 100)],
///         _ => vec![],
///     }
/// }
///
/// assert_eq!(
///     bellman_ford(&0, successors, |&n| n == 2),
///     Err(BellmanFordError::CostOverflow)
/// );
/// ```
pub fn bellman_ford<N, C, FN, IN, FS>(
    start: &N,
    mut successors: FN,
    mut success: FS,
) -> Result<Option<(Vec<N>, C)>, BellmanFordError>
where
    N: Eq + Hash + Clone,
    C: Ord + Copy + Zero + CheckedAdd,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, C)>,
    FS: FnMut(&N) -> bool,
{
    let res = run_bellman_ford(start, &mut successors)?;

    let best_target = res
        .nodes
        .iter()
        .zip(&res.dists)
        .enumerate()
        .filter_map(|(idx, (node, &cost))| {
            let cost = cost?;
            success(node).then_some((idx, cost))
        })
        .min_by_key(|&(_, cost)| cost);

    Ok(best_target.map(|(target, cost)| {
        let mut path = Vec::new();
        let mut i = target;
        while let Some(node) = res.nodes.get_index(i) {
            path.push(node.clone());
            i = res.predecessors[i];
        }
        path.reverse();
        (path, cost)
    }))
}

/// Determine all reachable nodes from a starting point as well as the minimum cost to reach them
/// and an optimal parent node using the [Bellman-Ford
/// algorithm](https://en.wikipedia.org/wiki/Bellman-Ford_algorithm) with
/// [Yen(1970)](https://doi.org/10.1090/qam/253822)'s forward/backward pass optimization.
///
/// - `start` is the starting node.
/// - `successors` returns a list of successors for a given node, along with the cost for moving
///   from the node to the successor. Costs may be negative.
///
/// The result is a map where every reachable node (not including `start`) is associated with
/// an optimal parent node and a cost from the start node.
///
/// The [`build_path`](super::dijkstra::build_path) function can be used to build a full path
/// from the starting point to one of the reachable targets.
///
/// # Errors
///
/// - [`BellmanFordError::NegativeCycle`] if a negative-weight cycle is reachable from `start`.
/// - [`BellmanFordError::CostOverflow`] if cost addition overflows `C`.
///
/// # Note
///
/// This algorithm traverses the entire subgraph reachable from `start`; therefore, the
/// reachable graph must be finite and every `successors` iterator must terminate.
///
/// This algorithm is specifically designed for graphs with negative costs. If all moving costs are
/// non-negative, then [Dijkstra](super::dijkstra)’s algorithm is a better choice.
///
/// # Example
///
/// We use a directed graph with negative edge weights and retrieve all optimal predecessors
/// and costs from node `0`.
///
/// ```
/// use pathfinding::prelude::{bellman_ford_all, build_path};
///
/// fn successors(&n: &u32) -> Vec<(u32, i32)> {
///     match n {
///         0 => vec![(1, 4), (2, 5)],
///         1 => vec![(2, -3), (3, 4)],
///         2 => vec![(3, 2)],
///         _ => vec![],
///     }
/// }
///
/// let reachables = bellman_ford_all(&0, successors).expect("no negative cycle or overflow");
/// assert_eq!(reachables.len(), 3);
/// assert_eq!(reachables[&1], (0, 4)); // 0 -> 1
/// assert_eq!(reachables[&2], (1, 1)); // 0 -> 1 -> 2
/// assert_eq!(reachables[&3], (2, 3)); // 0 -> 1 -> 2 -> 3
/// assert_eq!(build_path(&3, &reachables), vec![0, 1, 2, 3]);
/// ```
pub fn bellman_ford_all<N, C, FN, IN>(
    start: &N,
    mut successors: FN,
) -> Result<HashMap<N, (N, C)>, BellmanFordError>
where
    N: Eq + Hash + Clone,
    C: Ord + Copy + Zero + CheckedAdd,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, C)>,
{
    let res = run_bellman_ford(start, &mut successors)?;

    Ok(res
        .nodes
        .iter()
        .zip(&res.predecessors)
        .zip(&res.dists)
        .skip(1)
        .filter_map(|((n, &p), &cost)| {
            let cost = cost?;
            let pred = res.nodes.get_index(p)?;
            Some((n.clone(), (pred.clone(), cost)))
        })
        .collect())
}

fn run_bellman_ford<N, C, FN, IN>(
    start: &N,
    successors: &mut FN,
) -> Result<BellmanFordResult<N, C>, BellmanFordError>
where
    N: Eq + Hash + Clone,
    C: Ord + Copy + Zero + CheckedAdd,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, C)>,
{
    let mut nodes: FxIndexSet<N> = FxIndexSet::default();
    nodes.insert(start.clone());

    let mut forward = Vec::new();
    let mut backward = Vec::new();

    let mut u = 0;
    while let Some(u_node) = nodes.get_index(u) {
        let succs = successors(u_node);
        for (v_node, cost) in succs {
            let (v, _) = nodes.insert_full(v_node);
            if u < v {
                forward.push((u, v, cost));
            } else {
                backward.push((u, v, cost));
            }
        }
        u += 1;
    }
    backward.reverse();

    let n = nodes.len();
    let mut dists: Vec<Option<C>> = vec![None; n];
    let mut predecessors: Vec<usize> = vec![usize::MAX; n];
    dists[0] = Some(Zero::zero());

    let max_iters = n.div_ceil(2);
    for _ in 0..max_iters {
        let mut updated = false;
        for &(u, v, c) in forward.iter().chain(&backward) {
            if relax_edge(&mut dists, &mut predecessors, u, v, c)? {
                updated = true;
            }
        }
        if !updated {
            return Ok(BellmanFordResult {
                nodes,
                dists,
                predecessors,
            });
        }
    }

    for &(u, v, c) in forward.iter().chain(&backward) {
        if let Some(du) = dists[u] {
            let new_cost = du.checked_add(&c).ok_or(BellmanFordError::CostOverflow)?;
            if dists[v].is_none_or(|dv| new_cost < dv) {
                return Err(BellmanFordError::NegativeCycle);
            }
        }
    }

    Ok(BellmanFordResult {
        nodes,
        dists,
        predecessors,
    })
}

#[inline]
fn relax_edge<C>(
    dists: &mut [Option<C>],
    predecessors: &mut [usize],
    u: usize,
    v: usize,
    c: C,
) -> Result<bool, BellmanFordError>
where
    C: Zero + Ord + Copy + CheckedAdd,
{
    let Some(du) = dists[u] else {
        return Ok(false);
    };

    let new_cost = du.checked_add(&c).ok_or(BellmanFordError::CostOverflow)?;
    if dists[v].is_none_or(|dv| new_cost < dv) {
        dists[v] = Some(new_cost);
        predecessors[v] = u;
        Ok(true)
    } else {
        Ok(false)
    }
}
