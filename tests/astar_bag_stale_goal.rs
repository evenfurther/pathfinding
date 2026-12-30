use pathfinding::prelude::astar_bag;

#[test]
fn goal_predicate_is_not_called_for_stale_entries() {
    let mut calls = 0;
    let result = astar_bag(
        &'S',
        |&node| match node {
            'S' => vec![('A', 8_u32), ('B', 1), ('C', 12)],
            'B' => vec![('A', 1)],
            _ => vec![],
        },
        |_| 0,
        |_| {
            calls += 1;
            calls == 4
        },
    );
    let (paths, cost) = result.unwrap();
    assert_eq!(
        (paths.collect::<Vec<_>>(), cost),
        (vec![vec!['S', 'C']], 12)
    );
}
