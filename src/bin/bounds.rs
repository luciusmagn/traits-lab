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

struct Checkpoint<I: __> {
    iterator: I,
    last: Option<I::Item>,
}

trait Labelled: __ {
    fn label(&self) -> String {
        format!("[{self}]")
    }
}

impl Labelled for i32 {}
impl Labelled for String {}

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

    let mut checkpoint = Checkpoint {
        iterator: 2..5,
        last: None,
    };
    checkpoint.last = checkpoint.iterator.next();
    assert_eq!(checkpoint.last, Some(2));
    assert_eq!(checkpoint.iterator.next(), Some(3));

    let mut checkpoint = Checkpoint {
        iterator: vec![String::from("first"), String::from("second")].into_iter(),
        last: None,
    };
    checkpoint.last = checkpoint.iterator.next();
    assert_eq!(checkpoint.last.as_deref(), Some("first"));
    assert_eq!(checkpoint.iterator.next().as_deref(), Some("second"));

    assert_eq!(42.label(), "[42]");
    assert_eq!(String::from("tram").label(), "[tram]");
}
