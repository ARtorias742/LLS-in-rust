use std::env;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use lls_in_rust::SpscRing;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<u8, String> {
    match args.first().map(String::as_str) {
        Some("--help" | "-h" | "help") | None => {
            print_help();
            Ok(0)
        }
        Some("--version" | "-V" | "version") => {
            println!("lls-in-rust {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        Some("health-check" | "health") => {
            println!(
                "{{\"status\":\"ok\",\"service\":\"lls-in-rust\",\"version\":\"{}\"}}",
                env!("CARGO_PKG_VERSION")
            );
            Ok(0)
        }
        Some("bench") => {
            let count: usize = args
                .get(1)
                .map(|s| s.parse().map_err(|_| format!("invalid count '{s}'")))
                .transpose()?
                .unwrap_or(1_000_000);
            run_bench(count);
            Ok(0)
        }
        Some(other) => Err(format!(
            "unknown command '{other}' (run 'lls-in-rust --help')"
        )),
    }
}

fn run_bench(count: usize) {
    let ring = Arc::new(SpscRing::new(1024));
    let producer_ring = Arc::clone(&ring);
    let start = Instant::now();
    let producer = thread::spawn(move || {
        for i in 0..count {
            let mut v = i;
            loop {
                match producer_ring.try_push(v) {
                    Ok(()) => break,
                    Err(back) => {
                        v = back;
                        std::hint::spin_loop();
                    }
                }
            }
        }
    });
    let mut received = 0usize;
    while received < count {
        if ring.try_pop().is_some() {
            received += 1;
        } else {
            std::hint::spin_loop();
        }
    }
    producer.join().expect("producer thread");
    let elapsed = start.elapsed();
    println!(
        "messages={count} elapsed={:?} throughput={:.0} msg/s",
        elapsed,
        count as f64 / elapsed.as_secs_f64()
    );
}

fn print_help() {
    println!(
        "lls-in-rust {} — low-latency SPSC ring buffer\n\nUSAGE:\n  lls-in-rust <command>\n\nCOMMANDS:\n  bench [count]    Run producer/consumer benchmark (default 1,000,000)\n  health-check     Print JSON liveness status\n  --help, --version\n",
        env!("CARGO_PKG_VERSION")
    );
}
