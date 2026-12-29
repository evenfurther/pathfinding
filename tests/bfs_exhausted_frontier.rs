use pathfinding::NodeRefs;
use pathfinding::prelude::bfs_bidirectional;
use std::cell::Cell;

#[test]
fn empty_endpoint_sets_need_no_expansion() {
    let calls = Cell::new(0);
    let neighbours = |_: &u8| {
        calls.set(calls.get() + 1);
        Vec::new()
    };
    let empty = NodeRefs::<u8>::from_iter([]);
    assert_eq!(
        bfs_bidirectional(empty.clone(), &1, neighbours, neighbours),
        None
    );
    assert_eq!(bfs_bidirectional(&0, empty, neighbours, neighbours), None);
    assert_eq!(calls.get(), 0);
}

#[test]
fn stop_when_forward_frontier_is_exhausted() {
    // The start is isolated; the target is at the end of a long directed path
    // in another component. No backwards expansion is needed.
    let backward_calls = Cell::new(0);
    let successors = |&n: &u16| {
        if (1..1000).contains(&n) {
            vec![n + 1]
        } else {
            vec![]
        }
    };
    let predecessors = |&n: &u16| {
        backward_calls.set(backward_calls.get() + 1);
        if n > 1 { vec![n - 1] } else { vec![] }
    };
    assert_eq!(bfs_bidirectional(&0, &1000, successors, predecessors), None);
    assert_eq!(backward_calls.get(), 0);
}

#[test]
fn stop_when_backward_frontier_is_exhausted() {
    // The start branches, so the next expansion is backwards. The goal has
    // no predecessors: the remaining forward frontier cannot reach it.
    let forward_calls = Cell::new(0);
    let successors = |&n: &u8| {
        forward_calls.set(forward_calls.get() + 1);
        match n {
            0 => vec![1, 2],
            1 => vec![3],
            _ => vec![],
        }
    };
    let predecessors = |&n: &u8| match n {
        1 | 2 => vec![0],
        3 => vec![1],
        _ => vec![],
    };
    assert_eq!(bfs_bidirectional(&0, &4, successors, predecessors), None);
    assert_eq!(forward_calls.get(), 1);
}

#[test]
fn overlapping_endpoint_sets_keep_zero_length_path() {
    let start = NodeRefs::from_iter([&0u8, &1]);
    let end = NodeRefs::from_iter([&1u8, &2]);
    let neighbours = |_: &u8| -> Vec<u8> { panic!("no expansion needed") };
    assert_eq!(
        bfs_bidirectional(start, end, neighbours, neighbours),
        Some(vec![1])
    );
}

#[test]
fn reachable_directed_graphs_keep_shortest_paths() {
    use pathfinding::prelude::bfs;

    // Compare all directed four-node graphs without self loops to the
    // one-directional search; this exercises uneven frontiers and cycles.
    const NODES: usize = 4;
    let edges: Vec<_> = (0..NODES)
        .flat_map(|from| {
            (0..NODES)
                .filter(move |&to| from != to)
                .map(move |to| (from, to))
        })
        .collect();
    for mask in 0..(1usize << edges.len()) {
        let mut successors = [const { Vec::new() }; NODES];
        let mut predecessors = [const { Vec::new() }; NODES];
        for (bit, &(from, to)) in edges.iter().enumerate() {
            if mask & (1 << bit) != 0 {
                successors[from].push(to);
                predecessors[to].push(from);
            }
        }
        let expected = bfs(&0, |&n| successors[n].clone(), |&n| n == NODES - 1);
        let actual = bfs_bidirectional(
            &0,
            &(NODES - 1),
            |&n| successors[n].clone(),
            |&n| predecessors[n].clone(),
        );
        assert_eq!(
            actual.as_ref().map(Vec::len),
            expected.as_ref().map(Vec::len)
        );
        if let Some(path) = actual {
            assert_eq!(path.first(), Some(&0));
            assert_eq!(path.last(), Some(&(NODES - 1)));
            assert!(
                path.windows(2)
                    .all(|edge| successors[edge[0]].contains(&edge[1]))
            );
        }
    }
}
