fn main() {
    println!("=== Rust 泛型演示 ===\n");

    // 1. 泛型函数
    let number = largest(&vec![34, 50, 25, 100, 65]);
    println!("最大的数: {}", number);

    let chars = largest(&vec!['y', 'm', 'a', 'q']);
    println!("最大的字符: {}", chars);

    // 2. 泛型结构体
    let point_i32 = Point { x: 5, y: 10 };
    let point_f64 = Point { x: 1.0, y: 4.0 };
    println!("Point<i32>: {:?}", point_i32);
    println!("Point<f64>: {:?}", point_f64);

    // 3. 泛型方法
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };
    let p3 = p1.mixup(p2);
    println!("p3.x = {:?}, p3.y = {:?}", p3.x, p3.y);

    // 4. 泛型枚举
    let some_number: Option<i32> = Some(5);
    let some_string: Option<&str> = Some("a string");
    let absent_number: Option<i32> = None;

    let ok_result: Result<i32, &str> = Ok(5);
    let err_result: Result<i32, &str> = Err("错误信息");

    println!("Option: {:?}, {:?}", some_number, some_string);
    println!("Result: {:?}, {:?}", ok_result, err_result);

    // 5. trait bound
    let pair = (3, 5);
    println!("pair 最大: {}", largest_pair(&pair));

    println!("\n=== 总结 ===");
    println!("泛型避免了代码重复，提供类型安全");
    println!("泛型在编译时展开（单态化），无运行时开销");
    println!("可以使用 trait bound 约束泛型类型");
    println!("标准库中的 Option、Result 都是泛型");
}

// 泛型函数
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// 泛型结构体
#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

// trait bound 在泛型中的应用
fn largest_pair<T: PartialOrd>(pair: &(T, T)) -> &T {
    if pair.0 > pair.1 {
        &pair.0
    } else {
        &pair.1
    }
}
