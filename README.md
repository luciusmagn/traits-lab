# Traits, generics and iterators

Complete the `todo!()` bodies.

## 1. Transit fares

In `src/bin/fares.rs`, implement `Fare` for both fare types. `FlatFare` charges
one fixed price. `MeteredFare` charges a boarding fee plus a fee for every stop.
All prices are in cents. The boarding fee applies even for zero stops.

Add a trait bound to `fare_table` and compute the price for every stop count in
order. In `cheapest`, compare different fare types for one trip. Return `None`
if there are no fares.

```sh
cargo run --bin fares
```

## 2. Temperature readings

In `src/bin/readings.rs`, implement `warm_readings` and `summarize`.

- `warm_readings` returns a lazy iterator over borrowed readings. Select valid
  readings at or above `minimum` and keep the original order.
- `summarize` uses `warm_readings` to return the sum and count of the selected
  temperatures. Return `(0, 0)` if there are no matches.

```sh
cargo run --bin readings
```

## 3. Grid traversal

In `src/bin/grid.rs`, implement `Grid::cells`, `Cells::next` and `IntoIterator`
for `&Grid<T>`. Both `grid.cells()` and `for cell in &grid` traverse the same
cells without moving or copying the values. Each item is `(x, y, &value)`.

The input vector contains complete rows from top to bottom. Within each row,
the input order is left to right. Traverse even rows from left to right and odd
rows from right to left. Coordinates start at zero. A 3 by 2 grid gives
`(0, 0), (1, 0), (2, 0), (2, 1), (1, 1), (0, 1)`. A grid with no cells gives
`None` on every call to `next`.

```sh
cargo run --bin grid
```