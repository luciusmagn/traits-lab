#![allow(dead_code)]

struct Grid<T> {
    width: usize,
    values: Vec<T>,
}

impl<T> Grid<T> {
    fn new(width: usize, height: usize, values: Vec<T>) -> Self {
        assert_eq!(width.checked_mul(height), Some(values.len()));
        Self { width, values }
    }

    fn cells(&self) -> Cells<'_, T> {
        todo!()
    }
}

struct Cells<'a, T> {
    grid: &'a Grid<T>,
    index: usize,
}

impl<'a, T> Iterator for Cells<'a, T> {
    type Item = (usize, usize, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = (usize, usize, &'a T);
    type IntoIter = Cells<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

fn main() {
    let grid = Grid::new(3, 3, ('a'..='i').collect());
    let cells: Vec<_> = grid.cells().map(|(x, y, value)| (x, y, *value)).collect();
    assert_eq!(
        cells,
        vec![
            (0, 0, 'a'),
            (1, 0, 'b'),
            (2, 0, 'c'),
            (2, 1, 'f'),
            (1, 1, 'e'),
            (0, 1, 'd'),
            (0, 2, 'g'),
            (1, 2, 'h'),
            (2, 2, 'i'),
        ]
    );
    let mut from_loop = Vec::new();
    for (x, y, value) in &grid {
        from_loop.push((x, y, *value));
    }
    assert_eq!(from_loop, cells);

    let column = Grid::new(1, 2, vec![String::from("top"), String::from("bottom")]);
    let mut cells = column.cells();
    assert_eq!(
        cells.next().map(|(x, y, s)| (x, y, s.as_str())),
        Some((0, 0, "top"))
    );
    assert_eq!(
        cells.next().map(|(x, y, s)| (x, y, s.as_str())),
        Some((0, 1, "bottom"))
    );
    assert!(cells.next().is_none());
    assert!(cells.next().is_none());

    let no_columns = Grid::<u8>::new(0, 3, vec![]);
    let no_rows = Grid::<u8>::new(3, 0, vec![]);
    assert!(no_columns.cells().next().is_none());
    assert!(no_rows.cells().next().is_none());

    println!("grid: ok");
}
