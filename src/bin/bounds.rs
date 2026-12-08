fn sorted_copy<T: __>(values: &[T]) -> Vec<T> {
    let mut sorted = values.to_vec();
    sorted.sort();
    sorted
}

fn describe_max<I, T>(items: I) -> Option<String>
where
    I: __,
    T: __,
{
    items.into_iter().max().map(|value| format!("{value}"))
}

fn last_and_remaining(mut items: __) -> (Option<i32>, usize) {
    let last = items.next_back();
    (last, items.len())
}

fn doubled(values: Vec<i32>) -> __ {
    values.into_iter().map(|value| value * 2)
}

fn main() {
    let words = ["pear", "apple", "apple"].map(String::from);
    assert_eq!(sorted_copy(&words), ["apple", "apple", "pear"]);
    assert_eq!(words, ["pear", "apple", "apple"]);

    assert_eq!(describe_max([3, 10, 2]).as_deref(), Some("10"));
    assert_eq!(describe_max(vec!["a", "c", "b"]).as_deref(), Some("c"));
    assert_eq!(describe_max(Vec::<i32>::new()), None);

    assert_eq!(last_and_remaining(2..7), (Some(6), 4));
    assert_eq!(last_and_remaining([4, 9].into_iter()), (Some(9), 1));
    assert_eq!(last_and_remaining(std::iter::empty()), (None, 0));

    let mut values = doubled(vec![1, 2, 3]);
    assert_eq!(values.len(), 3);
    assert_eq!(values.next_back(), Some(6));
    let mut copy = values.clone();
    assert_eq!(values.next(), Some(2));
    assert_eq!(values.len(), 1);
    assert_eq!(copy.next(), Some(2));
    assert_eq!(copy.next(), Some(4));
}
