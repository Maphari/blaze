# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_blaze_global_optspecs
    string join \n g/glob F/fixed-strings r/regex p/full-path t/type= e/extension= S/size= changed-within= changed-before= E/exclude= s/case-sensitive i/ignore-case H/hidden n/no-ignore no-ignore-vcs u/unrestricted follow a/absolute-path l/list L/long 0/print0 color= m/modified d/max-depth= min-depth= max-results= j/threads= one-file-system q/quiet show-errors x/exec= X/exec-batch= generate-completions= h/help V/version
end

function __fish_blaze_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_blaze_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_blaze_using_subcommand
    set -l cmd (__fish_blaze_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c blaze -n "__fish_blaze_needs_command" -s t -l type -d 'Filter by type: f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)' -r
complete -c blaze -n "__fish_blaze_needs_command" -s e -l extension -d 'Filter by file extension(s) (comma-separated)' -r
complete -c blaze -n "__fish_blaze_needs_command" -s S -l size -d 'Filter by file size (e.g. +1M, -500k, 100b)' -r
complete -c blaze -n "__fish_blaze_needs_command" -l changed-within -d 'Filter by modification time (newer than, e.g. 1h, 2d, 2024-01-01)' -r
complete -c blaze -n "__fish_blaze_needs_command" -l changed-before -d 'Filter by modification time (older than, e.g. 1h, 2d, 2024-01-01)' -r
complete -c blaze -n "__fish_blaze_needs_command" -s E -l exclude -d 'Exclude files/directories matching a glob pattern (can be repeated)' -r
complete -c blaze -n "__fish_blaze_needs_command" -l color -d 'When to use color: auto, always, never (default: auto)' -r
complete -c blaze -n "__fish_blaze_needs_command" -s d -l max-depth -d 'Maximum search depth (default: unlimited)' -r
complete -c blaze -n "__fish_blaze_needs_command" -l min-depth -d 'Minimum search depth' -r
complete -c blaze -n "__fish_blaze_needs_command" -l max-results -d 'Limit number of search results' -r
complete -c blaze -n "__fish_blaze_needs_command" -s j -l threads -d 'Number of threads to use' -r
complete -c blaze -n "__fish_blaze_needs_command" -s x -l exec -d 'Execute command for each search result (placeholders: {}, {/}, {//}, {.}, {/.})' -r
complete -c blaze -n "__fish_blaze_needs_command" -s X -l exec-batch -d 'Execute command once with all search results as arguments' -r
complete -c blaze -n "__fish_blaze_needs_command" -l generate-completions -d 'Generate shell completion script (bash, zsh, fish, powershell, elvish)' -r
complete -c blaze -n "__fish_blaze_needs_command" -s g -l glob -d 'Glob-based search (default: regex)'
complete -c blaze -n "__fish_blaze_needs_command" -s F -l fixed-strings -d 'Treat pattern as a literal string'
complete -c blaze -n "__fish_blaze_needs_command" -s r -l regex -d 'Force regex mode (default for non-glob, non-fixed)'
complete -c blaze -n "__fish_blaze_needs_command" -s p -l full-path -d 'Perform a search on the full path (not just basename)'
complete -c blaze -n "__fish_blaze_needs_command" -s s -l case-sensitive -d 'Case-sensitive search (default: smart case)'
complete -c blaze -n "__fish_blaze_needs_command" -s i -l ignore-case -d 'Ignore case (default: smart case)'
complete -c blaze -n "__fish_blaze_needs_command" -s H -l hidden -d 'Include hidden files and directories'
complete -c blaze -n "__fish_blaze_needs_command" -s n -l no-ignore -d 'Do not respect .gitignore'
complete -c blaze -n "__fish_blaze_needs_command" -l no-ignore-vcs -d 'Do not respect .gitignore (VCS only)'
complete -c blaze -n "__fish_blaze_needs_command" -s u -l unrestricted -d 'Shorthand for --hidden --no-ignore'
complete -c blaze -n "__fish_blaze_needs_command" -l follow -d 'Follow symbolic links'
complete -c blaze -n "__fish_blaze_needs_command" -s a -l absolute-path -d 'Show absolute file paths instead of relative'
complete -c blaze -n "__fish_blaze_needs_command" -s l -l list -d 'Simple list output (one result per line)'
complete -c blaze -n "__fish_blaze_needs_command" -s L -l long -d 'Print results with details (size, date, permissions)'
complete -c blaze -n "__fish_blaze_needs_command" -s 0 -l print0 -d 'Separate results by NUL character'
complete -c blaze -n "__fish_blaze_needs_command" -s m -l modified -d 'Sort results by modification time (newest first)'
complete -c blaze -n "__fish_blaze_needs_command" -l one-file-system -d 'Do not descend into different file systems'
complete -c blaze -n "__fish_blaze_needs_command" -s q -l quiet -d 'Only show search results count, suppress normal output'
complete -c blaze -n "__fish_blaze_needs_command" -l show-errors -d 'Display filesystem errors'
complete -c blaze -n "__fish_blaze_needs_command" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_needs_command" -s V -l version -d 'Print version'
complete -c blaze -n "__fish_blaze_needs_command" -a "bench" -d 'Benchmark command execution'
complete -c blaze -n "__fish_blaze_needs_command" -a "diff" -d 'Compare files or show git diffs'
complete -c blaze -n "__fish_blaze_needs_command" -a "du" -d 'Analyze disk usage'
complete -c blaze -n "__fish_blaze_needs_command" -a "jq" -d 'Process JSON with jq filters'
complete -c blaze -n "__fish_blaze_needs_command" -a "log" -d 'Watch and filter log files'
complete -c blaze -n "__fish_blaze_needs_command" -a "net" -d 'Network diagnostic tools'
complete -c blaze -n "__fish_blaze_needs_command" -a "ps" -d 'Display system process information'
complete -c blaze -n "__fish_blaze_needs_command" -a "rename" -d 'Batch rename files'
complete -c blaze -n "__fish_blaze_needs_command" -a "serve" -d 'Start an HTTP file server'
complete -c blaze -n "__fish_blaze_needs_command" -a "shell" -d 'Interactive REPL for blaze features'
complete -c blaze -n "__fish_blaze_needs_command" -a "stats" -d 'Count lines of code per language'
complete -c blaze -n "__fish_blaze_needs_command" -a "view" -d 'Display files with syntax highlighting'
complete -c blaze -n "__fish_blaze_needs_command" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c blaze -n "__fish_blaze_using_subcommand bench" -s c -l count -d 'Number of iterations' -r
complete -c blaze -n "__fish_blaze_using_subcommand bench" -s w -l warmup -d 'Number of warmup iterations (not counted)' -r
complete -c blaze -n "__fish_blaze_using_subcommand bench" -l json -d 'Output as JSON'
complete -c blaze -n "__fish_blaze_using_subcommand bench" -l csv -d 'Output as CSV'
complete -c blaze -n "__fish_blaze_using_subcommand bench" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand diff" -s C -l context -d 'Context lines for diff output' -r
complete -c blaze -n "__fish_blaze_using_subcommand diff" -l color -d 'Color output: auto, always, never' -r
complete -c blaze -n "__fish_blaze_using_subcommand diff" -s g -l git -d 'Show git diff (unstaged changes) instead of file comparison'
complete -c blaze -n "__fish_blaze_using_subcommand diff" -l unified -d 'Unified diff format (default)'
complete -c blaze -n "__fish_blaze_using_subcommand diff" -s s -l side-by-side -d 'Side-by-side view'
complete -c blaze -n "__fish_blaze_using_subcommand diff" -s w -l ignore-whitespace -d 'Ignore whitespace changes'
complete -c blaze -n "__fish_blaze_using_subcommand diff" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand du" -s d -l max-depth -d 'Maximum depth to descend' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -l min-depth -d 'Minimum depth to display' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -s S -l max-size -d 'Only show files/dirs larger than this size (e.g. +1M, -500k)' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -s s -l min-size -d 'Only show files/dirs larger than this size (e.g. +1M, -500k)' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -s E -l exclude -d 'Exclude files/directories matching a glob pattern (can be repeated)' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -l sort -d 'Sort by: name, size (default: size)' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -s L -l limit -d 'Limit the number of entries shown' -r
complete -c blaze -n "__fish_blaze_using_subcommand du" -s a -l all -d 'Include hidden files and directories'
complete -c blaze -n "__fish_blaze_using_subcommand du" -s r -l reverse -d 'Reverse sort order'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l tree -d 'Tree view output (default)'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l summary -d 'Show summary per top-level directory only'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l json -d 'Output as JSON'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l csv -d 'Output as CSV'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l si -d 'Use SI units (1000, not 1024)'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l apparent-size -d 'Show apparent size instead of disk usage'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l no-header -d 'Don\'t show header row'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l follow -d 'Follow symbolic links'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l config-file -d 'Print the default config file path'
complete -c blaze -n "__fish_blaze_using_subcommand du" -l config-dir -d 'Print the config directory path'
complete -c blaze -n "__fish_blaze_using_subcommand du" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand jq" -s r -l raw-output -d 'Raw output: print strings without JSON quoting'
complete -c blaze -n "__fish_blaze_using_subcommand jq" -s c -l compact-output -d 'Compact output: print each result on one line'
complete -c blaze -n "__fish_blaze_using_subcommand jq" -s s -l slurp -d 'Slurp all input JSON values into an array and apply filter once'
complete -c blaze -n "__fish_blaze_using_subcommand jq" -s n -l null-input -d 'Null input: start with `null` instead of reading input (useful for constructing values)'
complete -c blaze -n "__fish_blaze_using_subcommand jq" -l monochrome -d 'Monochrome output: no color'
complete -c blaze -n "__fish_blaze_using_subcommand jq" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand log" -s n -l tail -d 'Number of tail lines to show initially' -r
complete -c blaze -n "__fish_blaze_using_subcommand log" -s F -l filter -d 'Filter pattern (case-insensitive substring match)' -r
complete -c blaze -n "__fish_blaze_using_subcommand log" -l output -d 'Output format: text, json, csv' -r
complete -c blaze -n "__fish_blaze_using_subcommand log" -s f -l follow -d 'Follow mode (like tail -f)'
complete -c blaze -n "__fish_blaze_using_subcommand log" -s H -l highlight -d 'Highlight filter matches in color'
complete -c blaze -n "__fish_blaze_using_subcommand log" -s v -l invert-match -d 'Invert match (show lines NOT matching filter)'
complete -c blaze -n "__fish_blaze_using_subcommand log" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand net; and not __fish_seen_subcommand_from scan dns ping help" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand net; and not __fish_seen_subcommand_from scan dns ping help" -f -a "scan" -d 'Scan open ports on a host'
complete -c blaze -n "__fish_blaze_using_subcommand net; and not __fish_seen_subcommand_from scan dns ping help" -f -a "dns" -d 'DNS lookup'
complete -c blaze -n "__fish_blaze_using_subcommand net; and not __fish_seen_subcommand_from scan dns ping help" -f -a "ping" -d 'HTTP ping — check if a URL is reachable'
complete -c blaze -n "__fish_blaze_using_subcommand net; and not __fish_seen_subcommand_from scan dns ping help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from scan" -s p -l ports -d 'Port range (e.g. 1-1000, 80,443, or comma-separated)' -r
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from scan" -l timeout -d 'Connection timeout in milliseconds' -r
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from scan" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from dns" -s s -l server -d 'DNS server to query' -r
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from dns" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from ping" -l timeout -d 'Timeout in seconds' -r
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from ping" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from help" -f -a "scan" -d 'Scan open ports on a host'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from help" -f -a "dns" -d 'DNS lookup'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from help" -f -a "ping" -d 'HTTP ping — check if a URL is reachable'
complete -c blaze -n "__fish_blaze_using_subcommand net; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s s -l sort -d 'Sort by column: pid, user, cpu, mem, state, time, name (default: cpu)' -r
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s w -l watch -d 'Watch mode: refresh every N seconds (default: 2)' -r
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s p -l pid -d 'Only show processes matching (comma-separated) PID(s)' -r
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s U -l user -d 'Filter by user name (e.g. "root", "maphari")' -r
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s o -l columns -d 'Custom columns to display (comma-separated)' -r
complete -c blaze -n "__fish_blaze_using_subcommand ps" -l limit -d 'Limit the number of processes shown' -r
complete -c blaze -n "__fish_blaze_using_subcommand ps" -l and -d 'AND mode: all keywords must match (default: OR — any keyword matches)'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s r -l reverse -d 'Reverse sort order'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s t -l tree -d 'Show process tree (parent-child relationships)'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s l -l long -d 'Show all columns (default: compact)'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s S -l summary -d 'Show system summary (total processes, CPU, memory)'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -l no-header -d 'Don\'t show header row'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -l list-columns -d 'List available column types and exit'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -l config-file -d 'Print the default config file path'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -l config-dir -d 'Print the config directory path'
complete -c blaze -n "__fish_blaze_using_subcommand ps" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c blaze -n "__fish_blaze_using_subcommand rename" -s n -l dry-run -d 'Dry run — show what would be renamed without doing it'
complete -c blaze -n "__fish_blaze_using_subcommand rename" -s r -l regex -d 'Treat pattern as regex (default: literal)'
complete -c blaze -n "__fish_blaze_using_subcommand rename" -s R -l recursive -d 'Recursive — scan subdirectories'
complete -c blaze -n "__fish_blaze_using_subcommand rename" -s f -l force -d 'Force rename even if target exists'
complete -c blaze -n "__fish_blaze_using_subcommand rename" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s p -l port -d 'Port to listen on' -r
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s H -l host -d 'Host address to bind to' -r
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s d -l dir -d 'Root directory to serve' -r
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s a -l auth -d 'Basic authentication (format: username:password)' -r
complete -c blaze -n "__fish_blaze_using_subcommand serve" -l no-listing -d 'Disable directory listing'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -l no-symlinks -d 'Don\'t follow symbolic links'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -l cors -d 'Enable CORS headers (Access-Control-Allow-Origin: *)'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s l -l log -d 'Enable request logging to stderr'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s o -l open -d 'Open browser on start'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -l config-file -d 'Print the default config file path'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -l config-dir -d 'Print the config directory path'
complete -c blaze -n "__fish_blaze_using_subcommand serve" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand shell" -l history-size -d 'Number of history entries to keep (default: 1000)' -r
complete -c blaze -n "__fish_blaze_using_subcommand shell" -l prompt -d 'Custom prompt string (default: "blaze> ")' -r
complete -c blaze -n "__fish_blaze_using_subcommand shell" -s d -l demo -d 'Demo mode: walk through all features interactively'
complete -c blaze -n "__fish_blaze_using_subcommand shell" -l debug -d 'Show debug information (parsed commands, timing)'
complete -c blaze -n "__fish_blaze_using_subcommand shell" -l monochrome -d 'Disable colored output in the shell'
complete -c blaze -n "__fish_blaze_using_subcommand shell" -l config-file -d 'Show the config file path'
complete -c blaze -n "__fish_blaze_using_subcommand shell" -l config-dir -d 'Show the config directory path'
complete -c blaze -n "__fish_blaze_using_subcommand shell" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s t -l type -d 'Filter by language(s) (comma-separated, e.g. "Rust,Python")' -r
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s s -l sort -d 'Sort by: name, files, lines, code, comments, blanks (default: name)' -r
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s E -l exclude -d 'Exclude patterns (e.g. "*.log", "vendor/")' -r
complete -c blaze -n "__fish_blaze_using_subcommand stats" -l salary -d 'Average salary per year (USD) for cost estimation (default: 120000)' -r
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s f -l files -d 'Show per-file statistics'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -l cocomo -d 'Show COCOMO cost estimates (effort, duration, team size, cost)'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -l json -d 'Output in JSON format'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s H -l hidden -d 'Include hidden files'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s n -l no-ignore -d 'Do not respect .gitignore'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -l git -d 'Show Git insights: author statistics and code churn'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -l list-languages -d 'List supported languages and their file extensions'
complete -c blaze -n "__fish_blaze_using_subcommand stats" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand view" -s l -l language -d 'Explicitly set the language for syntax highlighting' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -s t -l theme -d 'Highlighting theme (see `--list-themes`)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l theme-dark -d 'Dark terminal theme' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l theme-light -d 'Light terminal theme' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l style -d 'Which style components to show: numbers, grid, header, changes, snip (comma-sep)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -s r -l line-range -d 'Only print lines from this range (e.g. `10:20`, `:30`, `40:`)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l paging -d 'When to use paging: auto, always, never (default: auto)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l pager -d 'Specify pager command (default: less)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l color -d 'When to use color: auto, always, never (default: auto)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -s H -l highlight-line -d 'Highlight line range (e.g. `5:10`, `3`, `7:`)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l file-name -d 'Custom filename to display (useful for stdin)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l binary -d 'How to handle binary files: no-printing, as-text' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l nonprintable-notation -d 'Non-printable character notation: caret, unicode' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l map-syntax -d 'Map a file extension/pattern to a syntax language (e.g. "*.py:Python")' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l diff-context -d 'Number of context lines to show around git changes' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l tabs -d 'Tab width (spaces per tab)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l wrap -d 'Wrap lines (default: wrap)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l cache -d 'Manage syntax highlighting cache (build, clear)' -r
complete -c blaze -n "__fish_blaze_using_subcommand view" -l no-line-numbers -d 'Disable line numbers (shorthand for --style=grid)'
complete -c blaze -n "__fish_blaze_using_subcommand view" -l plain -d 'Disable the grid / decorations'
complete -c blaze -n "__fish_blaze_using_subcommand view" -s A -l show-all -d 'Show all non-printable characters (like `cat -A`)'
complete -c blaze -n "__fish_blaze_using_subcommand view" -s s -l squeeze-blank -d 'Squeeze consecutive blank lines'
complete -c blaze -n "__fish_blaze_using_subcommand view" -s d -l diff -d 'Only show lines added/modified/removed relative to git index'
complete -c blaze -n "__fish_blaze_using_subcommand view" -s S -l chop-long-lines -d 'Chop long lines instead of wrapping (shorthand for --wrap=never)'
complete -c blaze -n "__fish_blaze_using_subcommand view" -l list-themes -d 'List available highlighting themes'
complete -c blaze -n "__fish_blaze_using_subcommand view" -l list-languages -d 'List supported languages'
complete -c blaze -n "__fish_blaze_using_subcommand view" -l config-file -d 'Show path to config file'
complete -c blaze -n "__fish_blaze_using_subcommand view" -l config-dir -d 'Show config directory'
complete -c blaze -n "__fish_blaze_using_subcommand view" -l no-config -d 'Do not load config file'
complete -c blaze -n "__fish_blaze_using_subcommand view" -s h -l help -d 'Print help'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "bench" -d 'Benchmark command execution'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "diff" -d 'Compare files or show git diffs'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "du" -d 'Analyze disk usage'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "jq" -d 'Process JSON with jq filters'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "log" -d 'Watch and filter log files'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "net" -d 'Network diagnostic tools'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "ps" -d 'Display system process information'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "rename" -d 'Batch rename files'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "serve" -d 'Start an HTTP file server'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "shell" -d 'Interactive REPL for blaze features'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "stats" -d 'Count lines of code per language'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "view" -d 'Display files with syntax highlighting'
complete -c blaze -n "__fish_blaze_using_subcommand help; and not __fish_seen_subcommand_from bench diff du jq log net ps rename serve shell stats view help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c blaze -n "__fish_blaze_using_subcommand help; and __fish_seen_subcommand_from net" -f -a "scan" -d 'Scan open ports on a host'
complete -c blaze -n "__fish_blaze_using_subcommand help; and __fish_seen_subcommand_from net" -f -a "dns" -d 'DNS lookup'
complete -c blaze -n "__fish_blaze_using_subcommand help; and __fish_seen_subcommand_from net" -f -a "ping" -d 'HTTP ping — check if a URL is reachable'
