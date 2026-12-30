use pathfinding::prelude::astar;

#[test]
fn goal_predicate_is_not_called_for_stale_entries() {
    let mut calls = 0;
    let result = astar(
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
    assert_eq!(result, Some((vec!['S', 'C'], 12)));
}
