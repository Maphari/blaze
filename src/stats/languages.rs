//! Language listing for `blaze stats`.
//!
//! Provides [`print_languages`] for printing supported languages and their
//! file extensions. Uses a hardcoded list of ~47 common languages out of
//! the 150+ that tokei can detect.

/// Print supported languages and their file extensions.
pub fn print_languages() {
    let known = vec![
        ("Assembly", "asm, s, S"),
        ("Bash", "sh, bash, .bashrc, .bash_profile"),
        ("C", "c, h"),
        ("C Header", "h"),
        ("C#", "cs"),
        ("C++", "cpp, cxx, cc, hpp, hxx, hh"),
        ("CMake", "cmake, CMakeLists.txt"),
        ("CSS", "css"),
        ("Dockerfile", "Dockerfile"),
        ("Elixir", "ex, exs"),
        ("Erlang", "erl, hrl"),
        ("Fish", "fish"),
        ("Go", "go"),
        ("Haskell", "hs"),
        ("HTML", "html, htm"),
        ("Java", "java"),
        ("JavaScript", "js, jsx, mjs, cjs"),
        ("JSON", "json"),
        ("Julia", "jl"),
        ("Jupyter Notebook", "ipynb"),
        ("Kotlin", "kt, kts"),
        ("Lua", "lua"),
        ("Makefile", "Makefile, makefile, GNUmakefile"),
        ("Markdown", "md, mdown, markdown"),
        ("Nix", "nix"),
        ("Objective-C", "m, mm"),
        ("OCaml", "ml, mli"),
        ("Perl", "pl, pm"),
        ("PHP", "php"),
        ("PowerShell", "ps1, psd1, psm1"),
        ("Python", "py, pyw"),
        ("R", "r, R"),
        ("Ruby", "rb"),
        ("Rust", "rs"),
        ("Sass", "scss, sass"),
        ("Scala", "scala"),
        ("Scheme", "scm, ss"),
        ("ShellScript", "sh, bash, zsh, ksh"),
        ("SQL", "sql"),
        ("Swift", "swift"),
        ("TOML", "toml"),
        ("TypeScript", "ts, tsx"),
        ("VimL", "vim"),
        ("XML", "xml, xsd, xsl, xslt"),
        ("YAML", "yaml, yml"),
        ("Zig", "zig"),
        ("Zsh", "zsh"),
    ];

    println!("Supported languages and their file extensions:");
    println!("{}", "-".repeat(60));

    let max_len = known.iter().map(|(name, _)| name.len()).max().unwrap_or(10);
    for (name, exts) in &known {
        println!("  {:<width$}  {}", name, exts, width = max_len);
    }
    println!();
    println!(
        "Note: This list shows ~{} of the 150+ languages tokei can detect.",
        known.len()
    );
    println!("      tokei detects additional languages by extension, shebang, and filename.");
}
