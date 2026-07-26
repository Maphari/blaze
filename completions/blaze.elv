
use builtin;
use str;

set edit:completion:arg-completer[blaze] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'blaze'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'blaze'= {
            cand -t 'Filter by type: f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)'
            cand --type 'Filter by type: f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)'
            cand -e 'Filter by file extension(s) (comma-separated)'
            cand --extension 'Filter by file extension(s) (comma-separated)'
            cand -S 'Filter by file size (e.g. +1M, -500k, 100b)'
            cand --size 'Filter by file size (e.g. +1M, -500k, 100b)'
            cand --changed-within 'Filter by modification time (newer than, e.g. 1h, 2d, 2024-01-01)'
            cand --changed-before 'Filter by modification time (older than, e.g. 1h, 2d, 2024-01-01)'
            cand -E 'Exclude files/directories matching a glob pattern (can be repeated)'
            cand --exclude 'Exclude files/directories matching a glob pattern (can be repeated)'
            cand --color 'When to use color: auto, always, never (default: auto)'
            cand -d 'Maximum search depth (default: unlimited)'
            cand --max-depth 'Maximum search depth (default: unlimited)'
            cand --min-depth 'Minimum search depth'
            cand --max-results 'Limit number of search results'
            cand -j 'Number of threads to use'
            cand --threads 'Number of threads to use'
            cand -x 'Execute command for each search result (placeholders: {}, {/}, {//}, {.}, {/.})'
            cand --exec 'Execute command for each search result (placeholders: {}, {/}, {//}, {.}, {/.})'
            cand -X 'Execute command once with all search results as arguments'
            cand --exec-batch 'Execute command once with all search results as arguments'
            cand --generate-completions 'Generate shell completion script (bash, zsh, fish, powershell, elvish)'
            cand -g 'Glob-based search (default: regex)'
            cand --glob 'Glob-based search (default: regex)'
            cand -F 'Treat pattern as a literal string'
            cand --fixed-strings 'Treat pattern as a literal string'
            cand -r 'Force regex mode (default for non-glob, non-fixed)'
            cand --regex 'Force regex mode (default for non-glob, non-fixed)'
            cand -p 'Perform a search on the full path (not just basename)'
            cand --full-path 'Perform a search on the full path (not just basename)'
            cand -s 'Case-sensitive search (default: smart case)'
            cand --case-sensitive 'Case-sensitive search (default: smart case)'
            cand -i 'Ignore case (default: smart case)'
            cand --ignore-case 'Ignore case (default: smart case)'
            cand -H 'Include hidden files and directories'
            cand --hidden 'Include hidden files and directories'
            cand -n 'Do not respect .gitignore'
            cand --no-ignore 'Do not respect .gitignore'
            cand --no-ignore-vcs 'Do not respect .gitignore (VCS only)'
            cand -u 'Shorthand for --hidden --no-ignore'
            cand --unrestricted 'Shorthand for --hidden --no-ignore'
            cand --follow 'Follow symbolic links'
            cand -a 'Show absolute file paths instead of relative'
            cand --absolute-path 'Show absolute file paths instead of relative'
            cand -l 'Simple list output (one result per line)'
            cand --list 'Simple list output (one result per line)'
            cand -L 'Print results with details (size, date, permissions)'
            cand --long 'Print results with details (size, date, permissions)'
            cand -0 'Separate results by NUL character'
            cand --print0 'Separate results by NUL character'
            cand -m 'Sort results by modification time (newest first)'
            cand --modified 'Sort results by modification time (newest first)'
            cand --one-file-system 'Do not descend into different file systems'
            cand -q 'Only show search results count, suppress normal output'
            cand --quiet 'Only show search results count, suppress normal output'
            cand --show-errors 'Display filesystem errors'
            cand -h 'Print help'
            cand --help 'Print help'
            cand -V 'Print version'
            cand --version 'Print version'
            cand bench 'Benchmark command execution'
            cand diff 'Compare files or show git diffs'
            cand du 'Analyze disk usage'
            cand jq 'Process JSON with jq filters'
            cand log 'Watch and filter log files'
            cand net 'Network diagnostic tools'
            cand ps 'Display system process information'
            cand rename 'Batch rename files'
            cand serve 'Start an HTTP file server'
            cand shell 'Interactive REPL for blaze features'
            cand stats 'Count lines of code per language'
            cand view 'Display files with syntax highlighting'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'blaze;bench'= {
            cand -c 'Number of iterations'
            cand --count 'Number of iterations'
            cand -w 'Number of warmup iterations (not counted)'
            cand --warmup 'Number of warmup iterations (not counted)'
            cand --json 'Output as JSON'
            cand --csv 'Output as CSV'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;diff'= {
            cand -C 'Context lines for diff output'
            cand --context 'Context lines for diff output'
            cand --color 'Color output: auto, always, never'
            cand -g 'Show git diff (unstaged changes) instead of file comparison'
            cand --git 'Show git diff (unstaged changes) instead of file comparison'
            cand --unified 'Unified diff format (default)'
            cand -s 'Side-by-side view'
            cand --side-by-side 'Side-by-side view'
            cand -w 'Ignore whitespace changes'
            cand --ignore-whitespace 'Ignore whitespace changes'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;du'= {
            cand -d 'Maximum depth to descend'
            cand --max-depth 'Maximum depth to descend'
            cand --min-depth 'Minimum depth to display'
            cand -S 'Only show files/dirs larger than this size (e.g. +1M, -500k)'
            cand --max-size 'Only show files/dirs larger than this size (e.g. +1M, -500k)'
            cand -s 'Only show files/dirs larger than this size (e.g. +1M, -500k)'
            cand --min-size 'Only show files/dirs larger than this size (e.g. +1M, -500k)'
            cand -E 'Exclude files/directories matching a glob pattern (can be repeated)'
            cand --exclude 'Exclude files/directories matching a glob pattern (can be repeated)'
            cand --sort 'Sort by: name, size (default: size)'
            cand -L 'Limit the number of entries shown'
            cand --limit 'Limit the number of entries shown'
            cand -a 'Include hidden files and directories'
            cand --all 'Include hidden files and directories'
            cand -r 'Reverse sort order'
            cand --reverse 'Reverse sort order'
            cand --tree 'Tree view output (default)'
            cand --summary 'Show summary per top-level directory only'
            cand --json 'Output as JSON'
            cand --csv 'Output as CSV'
            cand --si 'Use SI units (1000, not 1024)'
            cand --apparent-size 'Show apparent size instead of disk usage'
            cand --no-header 'Don''t show header row'
            cand --follow 'Follow symbolic links'
            cand --config-file 'Print the default config file path'
            cand --config-dir 'Print the config directory path'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;jq'= {
            cand -r 'Raw output: print strings without JSON quoting'
            cand --raw-output 'Raw output: print strings without JSON quoting'
            cand -c 'Compact output: print each result on one line'
            cand --compact-output 'Compact output: print each result on one line'
            cand -s 'Slurp all input JSON values into an array and apply filter once'
            cand --slurp 'Slurp all input JSON values into an array and apply filter once'
            cand -n 'Null input: start with `null` instead of reading input (useful for constructing values)'
            cand --null-input 'Null input: start with `null` instead of reading input (useful for constructing values)'
            cand --monochrome 'Monochrome output: no color'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;log'= {
            cand -n 'Number of tail lines to show initially'
            cand --tail 'Number of tail lines to show initially'
            cand -F 'Filter pattern (case-insensitive substring match)'
            cand --filter 'Filter pattern (case-insensitive substring match)'
            cand --output 'Output format: text, json, csv'
            cand -f 'Follow mode (like tail -f)'
            cand --follow 'Follow mode (like tail -f)'
            cand -H 'Highlight filter matches in color'
            cand --highlight 'Highlight filter matches in color'
            cand -v 'Invert match (show lines NOT matching filter)'
            cand --invert-match 'Invert match (show lines NOT matching filter)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;net'= {
            cand -h 'Print help'
            cand --help 'Print help'
            cand scan 'Scan open ports on a host'
            cand dns 'DNS lookup'
            cand ping 'HTTP ping — check if a URL is reachable'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'blaze;net;scan'= {
            cand -p 'Port range (e.g. 1-1000, 80,443, or comma-separated)'
            cand --ports 'Port range (e.g. 1-1000, 80,443, or comma-separated)'
            cand --timeout 'Connection timeout in milliseconds'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;net;dns'= {
            cand -s 'DNS server to query'
            cand --server 'DNS server to query'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;net;ping'= {
            cand --timeout 'Timeout in seconds'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;net;help'= {
            cand scan 'Scan open ports on a host'
            cand dns 'DNS lookup'
            cand ping 'HTTP ping — check if a URL is reachable'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'blaze;net;help;scan'= {
        }
        &'blaze;net;help;dns'= {
        }
        &'blaze;net;help;ping'= {
        }
        &'blaze;net;help;help'= {
        }
        &'blaze;ps'= {
            cand -s 'Sort by column: pid, user, cpu, mem, state, time, name (default: cpu)'
            cand --sort 'Sort by column: pid, user, cpu, mem, state, time, name (default: cpu)'
            cand -w 'Watch mode: refresh every N seconds (default: 2)'
            cand --watch 'Watch mode: refresh every N seconds (default: 2)'
            cand -p 'Only show processes matching (comma-separated) PID(s)'
            cand --pid 'Only show processes matching (comma-separated) PID(s)'
            cand -U 'Filter by user name (e.g. "root", "maphari")'
            cand --user 'Filter by user name (e.g. "root", "maphari")'
            cand -o 'Custom columns to display (comma-separated)'
            cand --columns 'Custom columns to display (comma-separated)'
            cand --limit 'Limit the number of processes shown'
            cand --and 'AND mode: all keywords must match (default: OR — any keyword matches)'
            cand -r 'Reverse sort order'
            cand --reverse 'Reverse sort order'
            cand -t 'Show process tree (parent-child relationships)'
            cand --tree 'Show process tree (parent-child relationships)'
            cand -l 'Show all columns (default: compact)'
            cand --long 'Show all columns (default: compact)'
            cand -S 'Show system summary (total processes, CPU, memory)'
            cand --summary 'Show system summary (total processes, CPU, memory)'
            cand --no-header 'Don''t show header row'
            cand --list-columns 'List available column types and exit'
            cand --config-file 'Print the default config file path'
            cand --config-dir 'Print the config directory path'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'blaze;rename'= {
            cand -n 'Dry run — show what would be renamed without doing it'
            cand --dry-run 'Dry run — show what would be renamed without doing it'
            cand -r 'Treat pattern as regex (default: literal)'
            cand --regex 'Treat pattern as regex (default: literal)'
            cand -R 'Recursive — scan subdirectories'
            cand --recursive 'Recursive — scan subdirectories'
            cand -f 'Force rename even if target exists'
            cand --force 'Force rename even if target exists'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;serve'= {
            cand -p 'Port to listen on'
            cand --port 'Port to listen on'
            cand -H 'Host address to bind to'
            cand --host 'Host address to bind to'
            cand -d 'Root directory to serve'
            cand --dir 'Root directory to serve'
            cand -a 'Basic authentication (format: username:password)'
            cand --auth 'Basic authentication (format: username:password)'
            cand --no-listing 'Disable directory listing'
            cand --no-symlinks 'Don''t follow symbolic links'
            cand --cors 'Enable CORS headers (Access-Control-Allow-Origin: *)'
            cand -l 'Enable request logging to stderr'
            cand --log 'Enable request logging to stderr'
            cand -o 'Open browser on start'
            cand --open 'Open browser on start'
            cand --config-file 'Print the default config file path'
            cand --config-dir 'Print the config directory path'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;shell'= {
            cand --history-size 'Number of history entries to keep (default: 1000)'
            cand --prompt 'Custom prompt string (default: "blaze> ")'
            cand -d 'Demo mode: walk through all features interactively'
            cand --demo 'Demo mode: walk through all features interactively'
            cand --debug 'Show debug information (parsed commands, timing)'
            cand --monochrome 'Disable colored output in the shell'
            cand --config-file 'Show the config file path'
            cand --config-dir 'Show the config directory path'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;stats'= {
            cand -t 'Filter by language(s) (comma-separated, e.g. "Rust,Python")'
            cand --type 'Filter by language(s) (comma-separated, e.g. "Rust,Python")'
            cand -s 'Sort by: name, files, lines, code, comments, blanks (default: name)'
            cand --sort 'Sort by: name, files, lines, code, comments, blanks (default: name)'
            cand -E 'Exclude patterns (e.g. "*.log", "vendor/")'
            cand --exclude 'Exclude patterns (e.g. "*.log", "vendor/")'
            cand --salary 'Average salary per year (USD) for cost estimation (default: 120000)'
            cand -f 'Show per-file statistics'
            cand --files 'Show per-file statistics'
            cand --cocomo 'Show COCOMO cost estimates (effort, duration, team size, cost)'
            cand --json 'Output in JSON format'
            cand -H 'Include hidden files'
            cand --hidden 'Include hidden files'
            cand -n 'Do not respect .gitignore'
            cand --no-ignore 'Do not respect .gitignore'
            cand --git 'Show Git insights: author statistics and code churn'
            cand --list-languages 'List supported languages and their file extensions'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;view'= {
            cand -l 'Explicitly set the language for syntax highlighting'
            cand --language 'Explicitly set the language for syntax highlighting'
            cand -t 'Highlighting theme (see `--list-themes`)'
            cand --theme 'Highlighting theme (see `--list-themes`)'
            cand --theme-dark 'Dark terminal theme'
            cand --theme-light 'Light terminal theme'
            cand --style 'Which style components to show: numbers, grid, header, changes, snip (comma-sep)'
            cand -r 'Only print lines from this range (e.g. `10:20`, `:30`, `40:`)'
            cand --line-range 'Only print lines from this range (e.g. `10:20`, `:30`, `40:`)'
            cand --paging 'When to use paging: auto, always, never (default: auto)'
            cand --pager 'Specify pager command (default: less)'
            cand --color 'When to use color: auto, always, never (default: auto)'
            cand -H 'Highlight line range (e.g. `5:10`, `3`, `7:`)'
            cand --highlight-line 'Highlight line range (e.g. `5:10`, `3`, `7:`)'
            cand --file-name 'Custom filename to display (useful for stdin)'
            cand --binary 'How to handle binary files: no-printing, as-text'
            cand --nonprintable-notation 'Non-printable character notation: caret, unicode'
            cand --map-syntax 'Map a file extension/pattern to a syntax language (e.g. "*.py:Python")'
            cand --diff-context 'Number of context lines to show around git changes'
            cand --tabs 'Tab width (spaces per tab)'
            cand --wrap 'Wrap lines (default: wrap)'
            cand --cache 'Manage syntax highlighting cache (build, clear)'
            cand --no-line-numbers 'Disable line numbers (shorthand for --style=grid)'
            cand --plain 'Disable the grid / decorations'
            cand -A 'Show all non-printable characters (like `cat -A`)'
            cand --show-all 'Show all non-printable characters (like `cat -A`)'
            cand -s 'Squeeze consecutive blank lines'
            cand --squeeze-blank 'Squeeze consecutive blank lines'
            cand -d 'Only show lines added/modified/removed relative to git index'
            cand --diff 'Only show lines added/modified/removed relative to git index'
            cand -S 'Chop long lines instead of wrapping (shorthand for --wrap=never)'
            cand --chop-long-lines 'Chop long lines instead of wrapping (shorthand for --wrap=never)'
            cand --list-themes 'List available highlighting themes'
            cand --list-languages 'List supported languages'
            cand --config-file 'Show path to config file'
            cand --config-dir 'Show config directory'
            cand --no-config 'Do not load config file'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'blaze;help'= {
            cand bench 'Benchmark command execution'
            cand diff 'Compare files or show git diffs'
            cand du 'Analyze disk usage'
            cand jq 'Process JSON with jq filters'
            cand log 'Watch and filter log files'
            cand net 'Network diagnostic tools'
            cand ps 'Display system process information'
            cand rename 'Batch rename files'
            cand serve 'Start an HTTP file server'
            cand shell 'Interactive REPL for blaze features'
            cand stats 'Count lines of code per language'
            cand view 'Display files with syntax highlighting'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'blaze;help;bench'= {
        }
        &'blaze;help;diff'= {
        }
        &'blaze;help;du'= {
        }
        &'blaze;help;jq'= {
        }
        &'blaze;help;log'= {
        }
        &'blaze;help;net'= {
            cand scan 'Scan open ports on a host'
            cand dns 'DNS lookup'
            cand ping 'HTTP ping — check if a URL is reachable'
        }
        &'blaze;help;net;scan'= {
        }
        &'blaze;help;net;dns'= {
        }
        &'blaze;help;net;ping'= {
        }
        &'blaze;help;ps'= {
        }
        &'blaze;help;rename'= {
        }
        &'blaze;help;serve'= {
        }
        &'blaze;help;shell'= {
        }
        &'blaze;help;stats'= {
        }
        &'blaze;help;view'= {
        }
        &'blaze;help;help'= {
        }
    ]
    $completions[$command]
}
