# 🚀 Tokio Time Interval Demo — Periodic Async Execution in Rust

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Tokio](https://img.shields.io/badge/Tokio-Time%20Utilities-blue?logo=rust)

---

## 📌 Overview

This project demonstrates how to run a periodic background task in Rust using Tokio’s
time-based utilities.
A worker runs at a fixed interval and performs repeated asynchronous work without blocking
the runtime.

The example focuses on clean periodic execution, state tracking, and graceful shutdown
using Tokio.

---

## 🎯 Motivation

I publish small, focused Rust projects to demonstrate concrete async patterns and runtime
behavior using Tokio.
This example highlights how to implement periodic background work in an asynchronous
environment while keeping execution predictable and clean.

---

## 🧠 Concepts Demonstrated

- Periodic execution using tokio::time::interval
- Non-blocking async loops
- Background worker patterns
- State tracking across async iterations
- Graceful task termination

---

## 🛠 Code Snapshot (Main Logic)

use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() {
    let mut ticker = interval(Duration::from_secs(1));
    let mut count = 0;
    let max_ticks = 5;

    loop {
        ticker.tick().await;
        count += 1;
        println!("tick {}", count);

        if count >= max_ticks {
            break;
        }
    }

    println!("Worker finished cleanly.");
}

---

## ▶️ Running the Project

cargo run

---

## ✅ Expected Output

tick 1
tick 2
tick 3
tick 4
tick 5
Worker finished cleanly.

---

## 🙋‍♂️ About Me

I'm a full stack developer from Argentina, with solid experience in Rust, asynchronous
programming, and backend-oriented systems.
I publish small, focused Rust projects like this one to demonstrate concrete async patterns,
runtime behavior, and clean Rust design.

---

## 🤝 Let’s Connect

GitHub: https://github.com/AntonioGastonBarbetta/
LinkedIn: https://www.linkedin.com/in/agbarbetta/
Email: a.g.barbetta@gmail.com

---

## 📎 Code Summary

This program creates a periodic asynchronous worker using tokio::time::interval.
The worker wakes up every second, increments an internal counter, and prints its progress.
After reaching a predefined number of ticks, the loop exits and the task terminates cleanly,
demonstrating controlled periodic execution and graceful shutdown in Tokio.
