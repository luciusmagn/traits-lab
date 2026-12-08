#![allow(dead_code, unused_variables)]

struct Reading {
    temperature: i32,
    valid: bool,
}

fn warm_readings(readings: &[Reading], minimum: i32) -> impl Iterator<Item = &Reading> + '_ {
    readings.iter().filter(move |_reading| todo!())
}

fn summarize(readings: &[Reading], minimum: i32) -> (i64, usize) {
    todo!()
}

fn main() {
    let readings = [
        Reading {
            temperature: 30,
            valid: false,
        },
        Reading {
            temperature: 24,
            valid: true,
        },
        Reading {
            temperature: 10,
            valid: true,
        },
        Reading {
            temperature: 20,
            valid: true,
        },
    ];
    let mut warm = warm_readings(&readings, 20);
    assert!(std::ptr::eq(warm.next().unwrap(), &readings[1]));
    assert!(std::ptr::eq(warm.next().unwrap(), &readings[3]));
    assert!(warm.next().is_none());
    assert_eq!(summarize(&readings, 20), (44, 2));
    assert_eq!(summarize(&readings, 25), (0, 0));
    assert_eq!(summarize(&[], 0), (0, 0));

    let extremes = [
        Reading {
            temperature: i32::MIN,
            valid: true,
        },
        Reading {
            temperature: i32::MIN,
            valid: true,
        },
    ];
    assert_eq!(summarize(&extremes, i32::MIN), (-4_294_967_296, 2));

    println!("readings: ok");
}
