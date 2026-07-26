
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'blaze' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'blaze'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'blaze' {
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Filter by type: f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter by type: f(ile), d(irectory), l(symlink), x(executable), e(mpty), s(ocket), p(ipe), c(har-device), b(lock-device)')
            [CompletionResult]::new('-e', '-e', [CompletionResultType]::ParameterName, 'Filter by file extension(s) (comma-separated)')
            [CompletionResult]::new('--extension', '--extension', [CompletionResultType]::ParameterName, 'Filter by file extension(s) (comma-separated)')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Filter by file size (e.g. +1M, -500k, 100b)')
            [CompletionResult]::new('--size', '--size', [CompletionResultType]::ParameterName, 'Filter by file size (e.g. +1M, -500k, 100b)')
            [CompletionResult]::new('--changed-within', '--changed-within', [CompletionResultType]::ParameterName, 'Filter by modification time (newer than, e.g. 1h, 2d, 2024-01-01)')
            [CompletionResult]::new('--changed-before', '--changed-before', [CompletionResultType]::ParameterName, 'Filter by modification time (older than, e.g. 1h, 2d, 2024-01-01)')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Exclude files/directories matching a glob pattern (can be repeated)')
            [CompletionResult]::new('--exclude', '--exclude', [CompletionResultType]::ParameterName, 'Exclude files/directories matching a glob pattern (can be repeated)')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to use color: auto, always, never (default: auto)')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Maximum search depth (default: unlimited)')
            [CompletionResult]::new('--max-depth', '--max-depth', [CompletionResultType]::ParameterName, 'Maximum search depth (default: unlimited)')
            [CompletionResult]::new('--min-depth', '--min-depth', [CompletionResultType]::ParameterName, 'Minimum search depth')
            [CompletionResult]::new('--max-results', '--max-results', [CompletionResultType]::ParameterName, 'Limit number of search results')
            [CompletionResult]::new('-j', '-j', [CompletionResultType]::ParameterName, 'Number of threads to use')
            [CompletionResult]::new('--threads', '--threads', [CompletionResultType]::ParameterName, 'Number of threads to use')
            [CompletionResult]::new('-x', '-x', [CompletionResultType]::ParameterName, 'Execute command for each search result (placeholders: {}, {/}, {//}, {.}, {/.})')
            [CompletionResult]::new('--exec', '--exec', [CompletionResultType]::ParameterName, 'Execute command for each search result (placeholders: {}, {/}, {//}, {.}, {/.})')
            [CompletionResult]::new('-X', '-X ', [CompletionResultType]::ParameterName, 'Execute command once with all search results as arguments')
            [CompletionResult]::new('--exec-batch', '--exec-batch', [CompletionResultType]::ParameterName, 'Execute command once with all search results as arguments')
            [CompletionResult]::new('--generate-completions', '--generate-completions', [CompletionResultType]::ParameterName, 'Generate shell completion script (bash, zsh, fish, powershell, elvish)')
            [CompletionResult]::new('-g', '-g', [CompletionResultType]::ParameterName, 'Glob-based search (default: regex)')
            [CompletionResult]::new('--glob', '--glob', [CompletionResultType]::ParameterName, 'Glob-based search (default: regex)')
            [CompletionResult]::new('-F', '-F ', [CompletionResultType]::ParameterName, 'Treat pattern as a literal string')
            [CompletionResult]::new('--fixed-strings', '--fixed-strings', [CompletionResultType]::ParameterName, 'Treat pattern as a literal string')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Force regex mode (default for non-glob, non-fixed)')
            [CompletionResult]::new('--regex', '--regex', [CompletionResultType]::ParameterName, 'Force regex mode (default for non-glob, non-fixed)')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Perform a search on the full path (not just basename)')
            [CompletionResult]::new('--full-path', '--full-path', [CompletionResultType]::ParameterName, 'Perform a search on the full path (not just basename)')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Case-sensitive search (default: smart case)')
            [CompletionResult]::new('--case-sensitive', '--case-sensitive', [CompletionResultType]::ParameterName, 'Case-sensitive search (default: smart case)')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Ignore case (default: smart case)')
            [CompletionResult]::new('--ignore-case', '--ignore-case', [CompletionResultType]::ParameterName, 'Ignore case (default: smart case)')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Include hidden files and directories')
            [CompletionResult]::new('--hidden', '--hidden', [CompletionResultType]::ParameterName, 'Include hidden files and directories')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Do not respect .gitignore')
            [CompletionResult]::new('--no-ignore', '--no-ignore', [CompletionResultType]::ParameterName, 'Do not respect .gitignore')
            [CompletionResult]::new('--no-ignore-vcs', '--no-ignore-vcs', [CompletionResultType]::ParameterName, 'Do not respect .gitignore (VCS only)')
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'Shorthand for --hidden --no-ignore')
            [CompletionResult]::new('--unrestricted', '--unrestricted', [CompletionResultType]::ParameterName, 'Shorthand for --hidden --no-ignore')
            [CompletionResult]::new('--follow', '--follow', [CompletionResultType]::ParameterName, 'Follow symbolic links')
            [CompletionResult]::new('-a', '-a', [CompletionResultType]::ParameterName, 'Show absolute file paths instead of relative')
            [CompletionResult]::new('--absolute-path', '--absolute-path', [CompletionResultType]::ParameterName, 'Show absolute file paths instead of relative')
            [CompletionResult]::new('-l', '-l', [CompletionResultType]::ParameterName, 'Simple list output (one result per line)')
            [CompletionResult]::new('--list', '--list', [CompletionResultType]::ParameterName, 'Simple list output (one result per line)')
            [CompletionResult]::new('-L', '-L ', [CompletionResultType]::ParameterName, 'Print results with details (size, date, permissions)')
            [CompletionResult]::new('--long', '--long', [CompletionResultType]::ParameterName, 'Print results with details (size, date, permissions)')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'Separate results by NUL character')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'Separate results by NUL character')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Sort results by modification time (newest first)')
            [CompletionResult]::new('--modified', '--modified', [CompletionResultType]::ParameterName, 'Sort results by modification time (newest first)')
            [CompletionResult]::new('--one-file-system', '--one-file-system', [CompletionResultType]::ParameterName, 'Do not descend into different file systems')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Only show search results count, suppress normal output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Only show search results count, suppress normal output')
            [CompletionResult]::new('--show-errors', '--show-errors', [CompletionResultType]::ParameterName, 'Display filesystem errors')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('bench', 'bench', [CompletionResultType]::ParameterValue, 'Benchmark command execution')
            [CompletionResult]::new('diff', 'diff', [CompletionResultType]::ParameterValue, 'Compare files or show git diffs')
            [CompletionResult]::new('du', 'du', [CompletionResultType]::ParameterValue, 'Analyze disk usage')
            [CompletionResult]::new('jq', 'jq', [CompletionResultType]::ParameterValue, 'Process JSON with jq filters')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Watch and filter log files')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Network diagnostic tools')
            [CompletionResult]::new('ps', 'ps', [CompletionResultType]::ParameterValue, 'Display system process information')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Batch rename files')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Start an HTTP file server')
            [CompletionResult]::new('shell', 'shell', [CompletionResultType]::ParameterValue, 'Interactive REPL for blaze features')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Count lines of code per language')
            [CompletionResult]::new('view', 'view', [CompletionResultType]::ParameterValue, 'Display files with syntax highlighting')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'blaze;bench' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Number of iterations')
            [CompletionResult]::new('--count', '--count', [CompletionResultType]::ParameterName, 'Number of iterations')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Number of warmup iterations (not counted)')
            [CompletionResult]::new('--warmup', '--warmup', [CompletionResultType]::ParameterName, 'Number of warmup iterations (not counted)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as JSON')
            [CompletionResult]::new('--csv', '--csv', [CompletionResultType]::ParameterName, 'Output as CSV')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;diff' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Context lines for diff output')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Context lines for diff output')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'Color output: auto, always, never')
            [CompletionResult]::new('-g', '-g', [CompletionResultType]::ParameterName, 'Show git diff (unstaged changes) instead of file comparison')
            [CompletionResult]::new('--git', '--git', [CompletionResultType]::ParameterName, 'Show git diff (unstaged changes) instead of file comparison')
            [CompletionResult]::new('--unified', '--unified', [CompletionResultType]::ParameterName, 'Unified diff format (default)')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Side-by-side view')
            [CompletionResult]::new('--side-by-side', '--side-by-side', [CompletionResultType]::ParameterName, 'Side-by-side view')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Ignore whitespace changes')
            [CompletionResult]::new('--ignore-whitespace', '--ignore-whitespace', [CompletionResultType]::ParameterName, 'Ignore whitespace changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;du' {
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Maximum depth to descend')
            [CompletionResult]::new('--max-depth', '--max-depth', [CompletionResultType]::ParameterName, 'Maximum depth to descend')
            [CompletionResult]::new('--min-depth', '--min-depth', [CompletionResultType]::ParameterName, 'Minimum depth to display')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Only show files/dirs larger than this size (e.g. +1M, -500k)')
            [CompletionResult]::new('--max-size', '--max-size', [CompletionResultType]::ParameterName, 'Only show files/dirs larger than this size (e.g. +1M, -500k)')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Only show files/dirs larger than this size (e.g. +1M, -500k)')
            [CompletionResult]::new('--min-size', '--min-size', [CompletionResultType]::ParameterName, 'Only show files/dirs larger than this size (e.g. +1M, -500k)')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Exclude files/directories matching a glob pattern (can be repeated)')
            [CompletionResult]::new('--exclude', '--exclude', [CompletionResultType]::ParameterName, 'Exclude files/directories matching a glob pattern (can be repeated)')
            [CompletionResult]::new('--sort', '--sort', [CompletionResultType]::ParameterName, 'Sort by: name, size (default: size)')
            [CompletionResult]::new('-L', '-L ', [CompletionResultType]::ParameterName, 'Limit the number of entries shown')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Limit the number of entries shown')
            [CompletionResult]::new('-a', '-a', [CompletionResultType]::ParameterName, 'Include hidden files and directories')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Include hidden files and directories')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Reverse sort order')
            [CompletionResult]::new('--reverse', '--reverse', [CompletionResultType]::ParameterName, 'Reverse sort order')
            [CompletionResult]::new('--tree', '--tree', [CompletionResultType]::ParameterName, 'Tree view output (default)')
            [CompletionResult]::new('--summary', '--summary', [CompletionResultType]::ParameterName, 'Show summary per top-level directory only')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as JSON')
            [CompletionResult]::new('--csv', '--csv', [CompletionResultType]::ParameterName, 'Output as CSV')
            [CompletionResult]::new('--si', '--si', [CompletionResultType]::ParameterName, 'Use SI units (1000, not 1024)')
            [CompletionResult]::new('--apparent-size', '--apparent-size', [CompletionResultType]::ParameterName, 'Show apparent size instead of disk usage')
            [CompletionResult]::new('--no-header', '--no-header', [CompletionResultType]::ParameterName, 'Don''t show header row')
            [CompletionResult]::new('--follow', '--follow', [CompletionResultType]::ParameterName, 'Follow symbolic links')
            [CompletionResult]::new('--config-file', '--config-file', [CompletionResultType]::ParameterName, 'Print the default config file path')
            [CompletionResult]::new('--config-dir', '--config-dir', [CompletionResultType]::ParameterName, 'Print the config directory path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;jq' {
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Raw output: print strings without JSON quoting')
            [CompletionResult]::new('--raw-output', '--raw-output', [CompletionResultType]::ParameterName, 'Raw output: print strings without JSON quoting')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Compact output: print each result on one line')
            [CompletionResult]::new('--compact-output', '--compact-output', [CompletionResultType]::ParameterName, 'Compact output: print each result on one line')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Slurp all input JSON values into an array and apply filter once')
            [CompletionResult]::new('--slurp', '--slurp', [CompletionResultType]::ParameterName, 'Slurp all input JSON values into an array and apply filter once')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Null input: start with `null` instead of reading input (useful for constructing values)')
            [CompletionResult]::new('--null-input', '--null-input', [CompletionResultType]::ParameterName, 'Null input: start with `null` instead of reading input (useful for constructing values)')
            [CompletionResult]::new('--monochrome', '--monochrome', [CompletionResultType]::ParameterName, 'Monochrome output: no color')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;log' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Number of tail lines to show initially')
            [CompletionResult]::new('--tail', '--tail', [CompletionResultType]::ParameterName, 'Number of tail lines to show initially')
            [CompletionResult]::new('-F', '-F ', [CompletionResultType]::ParameterName, 'Filter pattern (case-insensitive substring match)')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Filter pattern (case-insensitive substring match)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: text, json, csv')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Follow mode (like tail -f)')
            [CompletionResult]::new('--follow', '--follow', [CompletionResultType]::ParameterName, 'Follow mode (like tail -f)')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Highlight filter matches in color')
            [CompletionResult]::new('--highlight', '--highlight', [CompletionResultType]::ParameterName, 'Highlight filter matches in color')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Invert match (show lines NOT matching filter)')
            [CompletionResult]::new('--invert-match', '--invert-match', [CompletionResultType]::ParameterName, 'Invert match (show lines NOT matching filter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;net' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan open ports on a host')
            [CompletionResult]::new('dns', 'dns', [CompletionResultType]::ParameterValue, 'DNS lookup')
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'HTTP ping — check if a URL is reachable')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'blaze;net;scan' {
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Port range (e.g. 1-1000, 80,443, or comma-separated)')
            [CompletionResult]::new('--ports', '--ports', [CompletionResultType]::ParameterName, 'Port range (e.g. 1-1000, 80,443, or comma-separated)')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Connection timeout in milliseconds')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;net;dns' {
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'DNS server to query')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'DNS server to query')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;net;ping' {
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Timeout in seconds')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;net;help' {
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan open ports on a host')
            [CompletionResult]::new('dns', 'dns', [CompletionResultType]::ParameterValue, 'DNS lookup')
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'HTTP ping — check if a URL is reachable')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'blaze;net;help;scan' {
            break
        }
        'blaze;net;help;dns' {
            break
        }
        'blaze;net;help;ping' {
            break
        }
        'blaze;net;help;help' {
            break
        }
        'blaze;ps' {
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Sort by column: pid, user, cpu, mem, state, time, name (default: cpu)')
            [CompletionResult]::new('--sort', '--sort', [CompletionResultType]::ParameterName, 'Sort by column: pid, user, cpu, mem, state, time, name (default: cpu)')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Watch mode: refresh every N seconds (default: 2)')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Watch mode: refresh every N seconds (default: 2)')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Only show processes matching (comma-separated) PID(s)')
            [CompletionResult]::new('--pid', '--pid', [CompletionResultType]::ParameterName, 'Only show processes matching (comma-separated) PID(s)')
            [CompletionResult]::new('-U', '-U ', [CompletionResultType]::ParameterName, 'Filter by user name (e.g. "root", "maphari")')
            [CompletionResult]::new('--user', '--user', [CompletionResultType]::ParameterName, 'Filter by user name (e.g. "root", "maphari")')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Custom columns to display (comma-separated)')
            [CompletionResult]::new('--columns', '--columns', [CompletionResultType]::ParameterName, 'Custom columns to display (comma-separated)')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Limit the number of processes shown')
            [CompletionResult]::new('--and', '--and', [CompletionResultType]::ParameterName, 'AND mode: all keywords must match (default: OR — any keyword matches)')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Reverse sort order')
            [CompletionResult]::new('--reverse', '--reverse', [CompletionResultType]::ParameterName, 'Reverse sort order')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Show process tree (parent-child relationships)')
            [CompletionResult]::new('--tree', '--tree', [CompletionResultType]::ParameterName, 'Show process tree (parent-child relationships)')
            [CompletionResult]::new('-l', '-l', [CompletionResultType]::ParameterName, 'Show all columns (default: compact)')
            [CompletionResult]::new('--long', '--long', [CompletionResultType]::ParameterName, 'Show all columns (default: compact)')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Show system summary (total processes, CPU, memory)')
            [CompletionResult]::new('--summary', '--summary', [CompletionResultType]::ParameterName, 'Show system summary (total processes, CPU, memory)')
            [CompletionResult]::new('--no-header', '--no-header', [CompletionResultType]::ParameterName, 'Don''t show header row')
            [CompletionResult]::new('--list-columns', '--list-columns', [CompletionResultType]::ParameterName, 'List available column types and exit')
            [CompletionResult]::new('--config-file', '--config-file', [CompletionResultType]::ParameterName, 'Print the default config file path')
            [CompletionResult]::new('--config-dir', '--config-dir', [CompletionResultType]::ParameterName, 'Print the config directory path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'blaze;rename' {
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Dry run — show what would be renamed without doing it')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Dry run — show what would be renamed without doing it')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Treat pattern as regex (default: literal)')
            [CompletionResult]::new('--regex', '--regex', [CompletionResultType]::ParameterName, 'Treat pattern as regex (default: literal)')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Recursive — scan subdirectories')
            [CompletionResult]::new('--recursive', '--recursive', [CompletionResultType]::ParameterName, 'Recursive — scan subdirectories')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Force rename even if target exists')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Force rename even if target exists')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;serve' {
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Port to listen on')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Port to listen on')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Host address to bind to')
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'Host address to bind to')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Root directory to serve')
            [CompletionResult]::new('--dir', '--dir', [CompletionResultType]::ParameterName, 'Root directory to serve')
            [CompletionResult]::new('-a', '-a', [CompletionResultType]::ParameterName, 'Basic authentication (format: username:password)')
            [CompletionResult]::new('--auth', '--auth', [CompletionResultType]::ParameterName, 'Basic authentication (format: username:password)')
            [CompletionResult]::new('--no-listing', '--no-listing', [CompletionResultType]::ParameterName, 'Disable directory listing')
            [CompletionResult]::new('--no-symlinks', '--no-symlinks', [CompletionResultType]::ParameterName, 'Don''t follow symbolic links')
            [CompletionResult]::new('--cors', '--cors', [CompletionResultType]::ParameterName, 'Enable CORS headers (Access-Control-Allow-Origin: *)')
            [CompletionResult]::new('-l', '-l', [CompletionResultType]::ParameterName, 'Enable request logging to stderr')
            [CompletionResult]::new('--log', '--log', [CompletionResultType]::ParameterName, 'Enable request logging to stderr')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Open browser on start')
            [CompletionResult]::new('--open', '--open', [CompletionResultType]::ParameterName, 'Open browser on start')
            [CompletionResult]::new('--config-file', '--config-file', [CompletionResultType]::ParameterName, 'Print the default config file path')
            [CompletionResult]::new('--config-dir', '--config-dir', [CompletionResultType]::ParameterName, 'Print the config directory path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;shell' {
            [CompletionResult]::new('--history-size', '--history-size', [CompletionResultType]::ParameterName, 'Number of history entries to keep (default: 1000)')
            [CompletionResult]::new('--prompt', '--prompt', [CompletionResultType]::ParameterName, 'Custom prompt string (default: "blaze> ")')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Demo mode: walk through all features interactively')
            [CompletionResult]::new('--demo', '--demo', [CompletionResultType]::ParameterName, 'Demo mode: walk through all features interactively')
            [CompletionResult]::new('--debug', '--debug', [CompletionResultType]::ParameterName, 'Show debug information (parsed commands, timing)')
            [CompletionResult]::new('--monochrome', '--monochrome', [CompletionResultType]::ParameterName, 'Disable colored output in the shell')
            [CompletionResult]::new('--config-file', '--config-file', [CompletionResultType]::ParameterName, 'Show the config file path')
            [CompletionResult]::new('--config-dir', '--config-dir', [CompletionResultType]::ParameterName, 'Show the config directory path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;stats' {
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Filter by language(s) (comma-separated, e.g. "Rust,Python")')
            [CompletionResult]::new('--type', '--type', [CompletionResultType]::ParameterName, 'Filter by language(s) (comma-separated, e.g. "Rust,Python")')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Sort by: name, files, lines, code, comments, blanks (default: name)')
            [CompletionResult]::new('--sort', '--sort', [CompletionResultType]::ParameterName, 'Sort by: name, files, lines, code, comments, blanks (default: name)')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Exclude patterns (e.g. "*.log", "vendor/")')
            [CompletionResult]::new('--exclude', '--exclude', [CompletionResultType]::ParameterName, 'Exclude patterns (e.g. "*.log", "vendor/")')
            [CompletionResult]::new('--salary', '--salary', [CompletionResultType]::ParameterName, 'Average salary per year (USD) for cost estimation (default: 120000)')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Show per-file statistics')
            [CompletionResult]::new('--files', '--files', [CompletionResultType]::ParameterName, 'Show per-file statistics')
            [CompletionResult]::new('--cocomo', '--cocomo', [CompletionResultType]::ParameterName, 'Show COCOMO cost estimates (effort, duration, team size, cost)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output in JSON format')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Include hidden files')
            [CompletionResult]::new('--hidden', '--hidden', [CompletionResultType]::ParameterName, 'Include hidden files')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Do not respect .gitignore')
            [CompletionResult]::new('--no-ignore', '--no-ignore', [CompletionResultType]::ParameterName, 'Do not respect .gitignore')
            [CompletionResult]::new('--git', '--git', [CompletionResultType]::ParameterName, 'Show Git insights: author statistics and code churn')
            [CompletionResult]::new('--list-languages', '--list-languages', [CompletionResultType]::ParameterName, 'List supported languages and their file extensions')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;view' {
            [CompletionResult]::new('-l', '-l', [CompletionResultType]::ParameterName, 'Explicitly set the language for syntax highlighting')
            [CompletionResult]::new('--language', '--language', [CompletionResultType]::ParameterName, 'Explicitly set the language for syntax highlighting')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Highlighting theme (see `--list-themes`)')
            [CompletionResult]::new('--theme', '--theme', [CompletionResultType]::ParameterName, 'Highlighting theme (see `--list-themes`)')
            [CompletionResult]::new('--theme-dark', '--theme-dark', [CompletionResultType]::ParameterName, 'Dark terminal theme')
            [CompletionResult]::new('--theme-light', '--theme-light', [CompletionResultType]::ParameterName, 'Light terminal theme')
            [CompletionResult]::new('--style', '--style', [CompletionResultType]::ParameterName, 'Which style components to show: numbers, grid, header, changes, snip (comma-sep)')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Only print lines from this range (e.g. `10:20`, `:30`, `40:`)')
            [CompletionResult]::new('--line-range', '--line-range', [CompletionResultType]::ParameterName, 'Only print lines from this range (e.g. `10:20`, `:30`, `40:`)')
            [CompletionResult]::new('--paging', '--paging', [CompletionResultType]::ParameterName, 'When to use paging: auto, always, never (default: auto)')
            [CompletionResult]::new('--pager', '--pager', [CompletionResultType]::ParameterName, 'Specify pager command (default: less)')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to use color: auto, always, never (default: auto)')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Highlight line range (e.g. `5:10`, `3`, `7:`)')
            [CompletionResult]::new('--highlight-line', '--highlight-line', [CompletionResultType]::ParameterName, 'Highlight line range (e.g. `5:10`, `3`, `7:`)')
            [CompletionResult]::new('--file-name', '--file-name', [CompletionResultType]::ParameterName, 'Custom filename to display (useful for stdin)')
            [CompletionResult]::new('--binary', '--binary', [CompletionResultType]::ParameterName, 'How to handle binary files: no-printing, as-text')
            [CompletionResult]::new('--nonprintable-notation', '--nonprintable-notation', [CompletionResultType]::ParameterName, 'Non-printable character notation: caret, unicode')
            [CompletionResult]::new('--map-syntax', '--map-syntax', [CompletionResultType]::ParameterName, 'Map a file extension/pattern to a syntax language (e.g. "*.py:Python")')
            [CompletionResult]::new('--diff-context', '--diff-context', [CompletionResultType]::ParameterName, 'Number of context lines to show around git changes')
            [CompletionResult]::new('--tabs', '--tabs', [CompletionResultType]::ParameterName, 'Tab width (spaces per tab)')
            [CompletionResult]::new('--wrap', '--wrap', [CompletionResultType]::ParameterName, 'Wrap lines (default: wrap)')
            [CompletionResult]::new('--cache', '--cache', [CompletionResultType]::ParameterName, 'Manage syntax highlighting cache (build, clear)')
            [CompletionResult]::new('--no-line-numbers', '--no-line-numbers', [CompletionResultType]::ParameterName, 'Disable line numbers (shorthand for --style=grid)')
            [CompletionResult]::new('--plain', '--plain', [CompletionResultType]::ParameterName, 'Disable the grid / decorations')
            [CompletionResult]::new('-A', '-A ', [CompletionResultType]::ParameterName, 'Show all non-printable characters (like `cat -A`)')
            [CompletionResult]::new('--show-all', '--show-all', [CompletionResultType]::ParameterName, 'Show all non-printable characters (like `cat -A`)')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Squeeze consecutive blank lines')
            [CompletionResult]::new('--squeeze-blank', '--squeeze-blank', [CompletionResultType]::ParameterName, 'Squeeze consecutive blank lines')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Only show lines added/modified/removed relative to git index')
            [CompletionResult]::new('--diff', '--diff', [CompletionResultType]::ParameterName, 'Only show lines added/modified/removed relative to git index')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Chop long lines instead of wrapping (shorthand for --wrap=never)')
            [CompletionResult]::new('--chop-long-lines', '--chop-long-lines', [CompletionResultType]::ParameterName, 'Chop long lines instead of wrapping (shorthand for --wrap=never)')
            [CompletionResult]::new('--list-themes', '--list-themes', [CompletionResultType]::ParameterName, 'List available highlighting themes')
            [CompletionResult]::new('--list-languages', '--list-languages', [CompletionResultType]::ParameterName, 'List supported languages')
            [CompletionResult]::new('--config-file', '--config-file', [CompletionResultType]::ParameterName, 'Show path to config file')
            [CompletionResult]::new('--config-dir', '--config-dir', [CompletionResultType]::ParameterName, 'Show config directory')
            [CompletionResult]::new('--no-config', '--no-config', [CompletionResultType]::ParameterName, 'Do not load config file')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'blaze;help' {
            [CompletionResult]::new('bench', 'bench', [CompletionResultType]::ParameterValue, 'Benchmark command execution')
            [CompletionResult]::new('diff', 'diff', [CompletionResultType]::ParameterValue, 'Compare files or show git diffs')
            [CompletionResult]::new('du', 'du', [CompletionResultType]::ParameterValue, 'Analyze disk usage')
            [CompletionResult]::new('jq', 'jq', [CompletionResultType]::ParameterValue, 'Process JSON with jq filters')
            [CompletionResult]::new('log', 'log', [CompletionResultType]::ParameterValue, 'Watch and filter log files')
            [CompletionResult]::new('net', 'net', [CompletionResultType]::ParameterValue, 'Network diagnostic tools')
            [CompletionResult]::new('ps', 'ps', [CompletionResultType]::ParameterValue, 'Display system process information')
            [CompletionResult]::new('rename', 'rename', [CompletionResultType]::ParameterValue, 'Batch rename files')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Start an HTTP file server')
            [CompletionResult]::new('shell', 'shell', [CompletionResultType]::ParameterValue, 'Interactive REPL for blaze features')
            [CompletionResult]::new('stats', 'stats', [CompletionResultType]::ParameterValue, 'Count lines of code per language')
            [CompletionResult]::new('view', 'view', [CompletionResultType]::ParameterValue, 'Display files with syntax highlighting')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'blaze;help;bench' {
            break
        }
        'blaze;help;diff' {
            break
        }
        'blaze;help;du' {
            break
        }
        'blaze;help;jq' {
            break
        }
        'blaze;help;log' {
            break
        }
        'blaze;help;net' {
            [CompletionResult]::new('scan', 'scan', [CompletionResultType]::ParameterValue, 'Scan open ports on a host')
            [CompletionResult]::new('dns', 'dns', [CompletionResultType]::ParameterValue, 'DNS lookup')
            [CompletionResult]::new('ping', 'ping', [CompletionResultType]::ParameterValue, 'HTTP ping — check if a URL is reachable')
            break
        }
        'blaze;help;net;scan' {
            break
        }
        'blaze;help;net;dns' {
            break
        }
        'blaze;help;net;ping' {
            break
        }
        'blaze;help;ps' {
            break
        }
        'blaze;help;rename' {
            break
        }
        'blaze;help;serve' {
            break
        }
        'blaze;help;shell' {
            break
        }
        'blaze;help;stats' {
            break
        }
        'blaze;help;view' {
            break
        }
        'blaze;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
