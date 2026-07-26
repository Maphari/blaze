use anyhow::Result;
use clap::Parser;
use std::process::Command;
use std::time::Instant;

use crate::bench::cli::BenchArgs;

pub fn run() -> Result<()> {
    let args = BenchArgs::parse();
    run_with_args(args)
}

pub fn run_with_args(args: BenchArgs) -> Result<()> {
    if args.command.is_empty() {
        anyhow::bail!("No command specified");
    }

    let program = &args.command[0];
    let cmd_args: Vec<&str> = args.command[1..].iter().map(String::as_str).collect();

    // Warmup
    for _ in 0..args.warmup {
        let status = Command::new(program).args(&cmd_args).status()?;
        if !status.success() {
            anyhow::bail!("Command failed during warmup");
        }
    }

    // Benchmark runs
    let mut times: Vec<f64> = Vec::with_capacity(args.count);
    for i in 0..args.count {
        let start = Instant::now();
        let status = Command::new(program).args(&cmd_args).status()?;
        let elapsed = start.elapsed();
        if !status.success() {
            anyhow::bail!("Command failed on iteration {}", i + 1);
        }
        times.push(elapsed.as_secs_f64());
    }

    // Compute statistics
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let min = times[0];
    let max = times[times.len() - 1];
    let mean: f64 = times.iter().sum::<f64>() / times.len() as f64;
    let median = if times.len().is_multiple_of(2) {
        (times[times.len() / 2 - 1] + times[times.len() / 2]) / 2.0
    } else {
        times[times.len() / 2]
    };

    let cmd_display = args.command.join(" ");

    if args.json {
        let stats = serde_json::json!({
            "command": cmd_display,
            "count": args.count,
            "min": min,
            "max": max,
            "mean": mean,
            "median": median,
            "times": times,
        });
        println!("{}", serde_json::to_string_pretty(&stats)?);
    } else if args.csv {
        println!("iteration,time_seconds");
        for (i, t) in times.iter().enumerate() {
            println!("{},{}", i + 1, t);
        }
        println!("min,{}", min);
        println!("max,{}", max);
        println!("mean,{}", mean);
        println!("median,{}", median);
    } else {
        println!("Benchmark: {}", cmd_display);
        println!("{} iterations ({} warmup):", args.count, args.warmup);
        println!("  Min:    {:.4}s", min);
        println!("  Max:    {:.4}s", max);
        println!("  Mean:   {:.4}s", mean);
        println!("  Median: {:.4}s", median);
        println!("  Total:  {:.4}s", times.iter().sum::<f64>());
    }

    Ok(())
}
