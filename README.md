# Traits, generics and iterators

## 1. Trait bounds

Replace the seven `__` holes in `src/bin/bounds.rs`. Keep the bodies and the
calls in `main` as given. Use `+` to combine trait bounds.

1. In `sorted_copy`, write the bounds inside `<...>` so that you can clone the
   values from the slice and sort the resulting vector.
2. In `describe_max`, fill in the `where` clause. The items must be comparable
   in a total order, and you must be able to format the maximum with `{}`.
3. In `last_and_remaining`, write an argument-position `impl Trait`. You need
   to take an `i32` from the back and get the exact remaining length.
4. In `doubled`, write a return-position `impl Trait`. The caller must be able
   to read `i32` values from either end, get the exact length and clone the
   iterator at the current position.
5. In `Checkpoint`, add a bound on the struct's type parameter so that the
   saved value can use the iterator's item type.
6. In `Labelled`, add the supertrait required by the default `label` method.

```sh
cargo run --bin bounds
```

## 2. Transit fares

In `src/bin/fares.rs`, define `Fare` and implement it for both fare types.
`FlatFare` charges one fixed price. `MeteredFare` charges a boarding fee plus a
fee for every stop. All prices are in cents. The boarding fee applies even for
zero stops.

Add a trait bound to `fare_table` and compute the price for every stop count in
order. In `cheapest`, compare different fare types for one trip. Return `None`
if there are no fares.

```sh
cargo run --bin fares
```

## 3. Temperature readings

In `src/bin/readings.rs`, implement `warm_readings` and `summarize`.

- `warm_readings` returns a lazy iterator over borrowed readings. Select valid
  readings at or above `minimum` and keep the original order.
- `summarize` uses `warm_readings` to return the sum and count of the selected
  temperatures. Return `(0, 0)` if there are no matches.

```sh
cargo run --bin readings
```

## 4. Grid traversal

In `src/bin/grid.rs`, implement `Grid::cells`, `Iterator` for `Cells<'a, T>` and
`IntoIterator` for `&Grid<T>`. Both `grid.cells()` and `for cell in &grid`
traverse the same cells without moving or copying the values. Each item is
`(x, y, &value)`.

The input vector contains complete rows from top to bottom. Within each row,
the input order is left to right. Traverse even rows from left to right and odd
rows from right to left. Coordinates start at zero. A 3 by 2 grid gives
`(0, 0), (1, 0), (2, 0), (2, 1), (1, 1), (0, 1)`. A grid with no cells gives
`None` on every call to `next`.

```sh
cargo run --bin grid
```