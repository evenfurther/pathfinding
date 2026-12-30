use pathfinding::prelude::{dijkstra, dijkstra_partial};

fn successors(node: char) -> Vec<(char, u32)> {
    match node {
        'S' => vec![('A', 8), ('B', 1), ('C', 12)],
        'B' => vec![('A', 1)],
        _ => vec![],
    }
}

#[test]
fn partial_stop_counts_examined_nodes_not_stale_entries() {
    let mut examined = Vec::new();
    let (paths, reached) = dijkstra_partial(
        &'S',
        |&node| successors(node),
        |&node| {
            examined.push(node);
            examined.len() == 4
        },
    );

    assert_eq!(examined, vec!['S', 'B', 'A', 'C']);
    assert_eq!(reached, Some('C'));
    assert_eq!(paths[&'A'], ('B', 2));
    assert_eq!(paths[&'C'], ('S', 12));
}

#[test]
fn dijkstra_success_does_not_match_a_stale_entry() {
    let mut examined = Vec::new();
    let result = dijkstra(
        &'S',
        |&node| successors(node),
        |&node| {
            examined.push(node);
            examined.len() == 4
        },
    );

    assert_eq!(examined, vec!['S', 'B', 'A', 'C']);
    assert_eq!(result, Some((vec!['S', 'C'], 12)));
}

#[test]
fn partial_stop_on_first_examination_is_unchanged() {
    let mut examined = Vec::new();
    let (_, reached) = dijkstra_partial(
        &'S',
        |&node| successors(node),
        |&node| {
            examined.push(node);
            node == 'A'
        },
    );

    assert_eq!(examined, vec!['S', 'B', 'A']);
    assert_eq!(reached, Some('A'));
}
