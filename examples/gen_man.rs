//! Generate man pages for blaze binaries.
//!
//! Run: `cargo run --example gen_man [output_dir]`
//! Default output dir: `./man/`

use clap::CommandFactory;
use clap_mangen::Man;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "man".to_string()));
    std::fs::create_dir_all(&out_dir)?;

    // Generate man page for blaze (search tool)
    let cmd = blazetools::cli::Args::command();
    let man = Man::new(cmd);
    man.render(&mut std::fs::File::create(out_dir.join("blaze.1"))?)?;
    println!("Generated: {}/blaze.1", out_dir.display());

    // Generate man page for blaze-view
    let view_cmd = blazetools::viewer::cli::ViewArgs::command();
    let view_man = Man::new(view_cmd);
    view_man.render(&mut std::fs::File::create(out_dir.join("blaze-view.1"))?)?;
    println!("Generated: {}/blaze-view.1", out_dir.display());

    // Generate man page for blaze-stats
    let stats_cmd = blazetools::stats::cli::StatsArgs::command();
    let stats_man = Man::new(stats_cmd);
    stats_man.render(&mut std::fs::File::create(out_dir.join("blaze-stats.1"))?)?;
    println!("Generated: {}/blaze-stats.1", out_dir.display());

    // Generate man page for blaze-du
    let du_cmd = blazetools::du::cli::DuArgs::command();
    let du_man = Man::new(du_cmd);
    du_man.render(&mut std::fs::File::create(out_dir.join("blaze-du.1"))?)?;
    println!("Generated: {}/blaze-du.1", out_dir.display());

    // Generate man page for blaze-serve
    let serve_cmd = blazetools::serve::cli::ServeArgs::command();
    let serve_man = Man::new(serve_cmd);
    serve_man.render(&mut std::fs::File::create(out_dir.join("blaze-serve.1"))?)?;
    println!("Generated: {}/blaze-serve.1", out_dir.display());

    // Generate man page for blaze-bench
    let bench_cmd = blazetools::bench::cli::BenchArgs::command();
    let bench_man = Man::new(bench_cmd);
    bench_man.render(&mut std::fs::File::create(out_dir.join("blaze-bench.1"))?)?;
    println!("Generated: {}/blaze-bench.1", out_dir.display());

    // Generate man page for blaze-diff
    let diff_cmd = blazetools::diff::cli::DiffArgs::command();
    let diff_man = Man::new(diff_cmd);
    diff_man.render(&mut std::fs::File::create(out_dir.join("blaze-diff.1"))?)?;
    println!("Generated: {}/blaze-diff.1", out_dir.display());

    // Generate man page for blaze-log
    let log_cmd = blazetools::log::cli::LogArgs::command();
    let log_man = Man::new(log_cmd);
    log_man.render(&mut std::fs::File::create(out_dir.join("blaze-log.1"))?)?;
    println!("Generated: {}/blaze-log.1", out_dir.display());

    // Generate man page for blaze-net
    let net_cmd = blazetools::net::cli::NetArgs::command();
    let net_man = Man::new(net_cmd);
    net_man.render(&mut std::fs::File::create(out_dir.join("blaze-net.1"))?)?;
    println!("Generated: {}/blaze-net.1", out_dir.display());

    // Generate man page for blaze-rename
    let rename_cmd = blazetools::rename::cli::RenameArgs::command();
    let rename_man = Man::new(rename_cmd);
    rename_man.render(&mut std::fs::File::create(out_dir.join("blaze-rename.1"))?)?;
    println!("Generated: {}/blaze-rename.1", out_dir.display());

    // Generate man page for blaze-ps
    let ps_cmd = blazetools::ps::cli::PsArgs::command();
    let ps_man = Man::new(ps_cmd);
    ps_man.render(&mut std::fs::File::create(out_dir.join("blaze-ps.1"))?)?;
    println!("Generated: {}/blaze-ps.1", out_dir.display());

    // Generate man page for blaze-jq
    let jq_cmd = blazetools::jq::cli::JqArgs::command();
    let jq_man = Man::new(jq_cmd);
    jq_man.render(&mut std::fs::File::create(out_dir.join("blaze-jq.1"))?)?;
    println!("Generated: {}/blaze-jq.1", out_dir.display());

    // Generate man page for blaze-shell
    let shell_cmd = blazetools::shell::cli::ShellArgs::command();
    let shell_man = Man::new(shell_cmd);
    shell_man.render(&mut std::fs::File::create(out_dir.join("blaze-shell.1"))?)?;
    println!("Generated: {}/blaze-shell.1", out_dir.display());

    Ok(())
}
