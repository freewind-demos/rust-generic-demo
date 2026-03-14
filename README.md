# Rust Generic Demo

## 简介

演示 Rust 的泛型编程。

## 基本原理

泛型避免代码重复，提供类型安全，在编译时展开（单态化）。

## 启动和使用

```bash
cargo run
```

## 教程

### 泛型函数

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    // ...
}
```

### 泛型结构体

```rust
struct Point<T, U> {
    x: T,
    y: U,
}
```

### Trait Bound

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T
```
