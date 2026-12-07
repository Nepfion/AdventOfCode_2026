use std::{cell::OnceCell, collections::HashMap, fs, path::Path, str::FromStr};

fn main() {
    let input_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(file!())
        .with_file_name("input.txt");

    let input = fs::read_to_string(&input_file).expect("failed to read input.txt");

    println!("Part 1: {:?}", solve_part1(&input, "SHOVEL"));
}

#[derive(Debug, Clone, Copy)]
struct Point2D {
    x: i32,
    y: i32,
}

impl Point2D {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl FromStr for Point2D {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (x, y) = input.split_once(',').expect("expected 'x,y'");
        let x = x.trim().parse::<i32>().expect("invalid 'x'");
        let y = y.trim().parse::<i32>().expect("invalid 'y'");
        Ok(Self::new(x, y))
    }
}

#[derive(Clone, Copy)]
enum NodeDescr<'a> {
    At(Point2D),
    Offset { offset: Point2D, target: &'a str },
    Between { first: &'a str, second: &'a str },
}

struct NodeVal<'a> {
    descr: NodeDescr<'a>,
    value: OnceCell<Point2D>,
}

struct Graph<'a> {
    nodes: HashMap<&'a str, NodeVal<'a>>,
}

impl<'a> Graph<'a> {
    fn parse(input: &'a str) -> Result<Self, String> {
        let mut nodes: HashMap<&'a str, NodeVal<'a>> = HashMap::new();

        for l in input.lines() {
            let mut parts = l.split(' ');
            let name = parts.next().unwrap();
            parts.next(); // skip 'is'

            let node = match parts.next().unwrap() {
                "at" => NodeDescr::At(parts.next().unwrap().parse::<Point2D>().unwrap()),
                "between" => {
                    let first = parts.next().unwrap();
                    parts.next();
                    let second = parts.next().unwrap();

                    NodeDescr::Between { first, second }
                }
                coord => {
                    parts.next();
                    let target = parts.next().unwrap();

                    NodeDescr::Offset {
                        offset: coord.parse::<Point2D>().unwrap(),
                        target,
                    }
                }
            };

            nodes.insert(
                name,
                NodeVal::<'a> {
                    descr: node,
                    value: OnceCell::new(),
                },
            );
        }

        Ok(Graph { nodes })
    }
}

fn solve_part1(input: &str, target: &str) -> Point2D {
    let graph = Graph::parse(input).unwrap();

    fn rec(graph: &Graph, node_name: &str) -> Point2D {
        let node = &graph.nodes[&node_name];

        *node.value.get_or_init(|| -> Point2D {
            match &node.descr {
                NodeDescr::At(point) => *point,
                NodeDescr::Between { first, second } => {
                    let a = rec(graph, first);
                    let b = rec(graph, second);

                    Point2D::new((a.x + b.x) / 2, (a.y + b.y) / 2)
                }
                NodeDescr::Offset { offset, target } => {
                    let target_coord = rec(graph, target);
                    Point2D::new(target_coord.x + offset.x, target_coord.y + offset.y)
                }
            }
        })
    }

    rec(&graph, target)
}
