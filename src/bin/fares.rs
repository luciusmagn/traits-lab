#![allow(dead_code, unused_variables)]

trait Fare {
    fn cents(&self, stops: u32) -> u64;
}

struct FlatFare {
    price: u32,
}

struct MeteredFare {
    boarding: u32,
    per_stop: u32,
}

impl Fare for FlatFare {
    fn cents(&self, stops: u32) -> u64 {
        todo!()
    }
}

impl Fare for MeteredFare {
    fn cents(&self, stops: u32) -> u64 {
        todo!()
    }
}

fn fare_table<T>(fare: &T, stops: &[u32]) -> Vec<u64> {
    todo!()
}

fn cheapest(fares: &[&dyn Fare], stops: u32) -> Option<u64> {
    todo!()
}

fn main() {
    let flat = FlatFare { price: 180 };
    let metered = MeteredFare {
        boarding: 100,
        per_stop: 20,
    };
    assert_eq!(fare_table(&flat, &[5, 0, 2]), vec![180, 180, 180]);
    assert_eq!(fare_table(&metered, &[5, 0, 2]), vec![200, 100, 140]);
    assert!(fare_table(&metered, &[]).is_empty());

    let fares: [&dyn Fare; 2] = [&flat, &metered];
    assert_eq!(cheapest(&fares, 2), Some(140));
    assert_eq!(cheapest(&fares, 4), Some(180));
    assert_eq!(cheapest(&fares, 5), Some(180));
    assert_eq!(cheapest(&[], 3), None);

    println!("fares: ok");
}
