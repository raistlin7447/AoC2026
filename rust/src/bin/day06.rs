//! Advent of Code 2026 day 6.

use std::collections::{HashMap, VecDeque};

/// The wiring as an undirected graph: light IDs and each light's neighbours, by index.
struct Graph<'a> {
    ids: Vec<&'a str>,
    adj: Vec<Vec<usize>>,
}

impl<'a> Graph<'a> {
    fn parse(input: &'a str) -> Self {
        let mut index: HashMap<&str, usize> = HashMap::new();
        let mut graph = Graph { ids: Vec::new(), adj: Vec::new() };
        let mut node = |graph: &mut Graph<'a>, id: &'a str| {
            *index.entry(id).or_insert_with(|| {
                graph.ids.push(id);
                graph.adj.push(Vec::new());
                graph.ids.len() - 1
            })
        };
        for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (from, tos) = line.split_once('-').expect("line without a dash");
            let a = node(&mut graph, from.trim());
            for to in tos.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                let b = node(&mut graph, to);
                if !graph.adj[a].contains(&b) {
                    graph.adj[a].push(b);
                    graph.adj[b].push(a);
                }
            }
        }
        graph
    }

    fn distances(&self, start: usize) -> Vec<usize> {
        let mut dist = vec![usize::MAX; self.ids.len()];
        dist[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(u) = queue.pop_front() {
            for &v in &self.adj[u] {
                if dist[v] == usize::MAX {
                    dist[v] = dist[u] + 1;
                    queue.push_back(v);
                }
            }
        }
        dist
    }
}

/// The middle light is the one exactly `side - 1` steps from each of the four corners.
fn part1(input: &str) -> String {
    let graph = Graph::parse(input);
    let side = (graph.ids.len() as f64).sqrt().round() as usize;
    let corners: Vec<usize> = (0..graph.ids.len()).filter(|&i| graph.adj[i].len() == 2).collect();
    assert_eq!(corners.len(), 4, "expected four corners");
    let dists: Vec<Vec<usize>> = corners.iter().map(|&c| graph.distances(c)).collect();
    let middle = (0..graph.ids.len())
        .find(|&i| dists.iter().all(|d| d[i] == side - 1))
        .expect("no middle light");
    graph.ids[middle].to_string()
}

type Point = (i64, i64);

/// Grid coordinates (column, row) for every light, in some orientation: a light's distances to
/// one corner and to a neighbouring corner fix its row and column.
fn layout(graph: &Graph) -> Vec<Point> {
    let side = (graph.ids.len() as f64).sqrt().round() as usize;
    let corner = (0..graph.ids.len()).find(|&i| graph.adj[i].len() == 2).expect("no corner");
    let d0 = graph.distances(corner);
    let next = (0..graph.ids.len())
        .find(|&i| graph.adj[i].len() == 2 && d0[i] == side - 1)
        .expect("no neighbouring corner");
    let d1 = graph.distances(next);
    let n = side as i64 - 1;
    d0.iter()
        .zip(&d1)
        .map(|(&a, &b)| {
            let (a, b) = (a as i64, b as i64);
            ((a - b + n) / 2, (a + b - n) / 2)
        })
        .collect()
}

/// Where light `id` lands once lights 1, 2 and 3 are placed at `anchors`: the linear map that takes
/// the grid offsets of 2 and 3 from 1 onto the anchors' offsets, applied to `id`'s offset.
fn place(input: &str, anchors: [Point; 3], id: &str) -> String {
    let graph = Graph::parse(input);
    let pos = layout(&graph);
    let at = |id: &str| pos[graph.ids.iter().position(|&x| x == id).expect("unknown light")];
    let sub = |p: Point, q: Point| (p.0 - q.0, p.1 - q.1);
    let p1 = at("1");
    let (a, b) = (sub(at("2"), p1), sub(at("3"), p1));
    let (u, v) = (sub(anchors[1], anchors[0]), sub(anchors[2], anchors[0]));
    let q = sub(at(id), p1);
    let det = a.0 * b.1 - a.1 * b.0;
    assert_ne!(det, 0, "lights 1, 2 and 3 are in a line");
    let alpha = b.1 * q.0 - b.0 * q.1;
    let beta = a.0 * q.1 - a.1 * q.0;
    let (x, y) = (alpha * u.0 + beta * v.0, alpha * u.1 + beta * v.1);
    assert!(x % det == 0 && y % det == 0, "light {id} lands off the integer grid");
    format!("{},{}", anchors[0].0 + x / det, anchors[0].1 + y / det)
}

fn part2(input: &str) -> String {
    place(input, [(47, 30), (29, 59), (56, 35)], "2026")
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "6");
    }

    #[test]
    fn part2_example() {
        assert_eq!(place(EXAMPLE, [(11, 20), (10, 22), (12, 20)], "7"), "12,22");
    }
}
