# cli-uniq

A constant-memory Unix `uniq` filter written in Rust. Collapses adjacent identical lines, counts run frequencies (`-c`), isolates duplicates (`-d`) or unique entries (`-u`), and supports case-insensitive matching (`-i`) plus optional output file targeting.

---

## Architecture

```text
  input file / stdin --> [ BufRead line stream ]
                                  |
                                  v
                 [ Run-Length State Machine (src/lib.rs) ]
                   current: Option<String>
                   current_key: String (lowercased if -i)
                   run_count: u64
                                  |
                  (on key change or EOF)
                                  v
                 [ Filter (-d / -u) + Format (-c) ] --> stdout or output file
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Single-pass run-length grouping state machine (`uniq_stream`) and `UniqOptions`. |
| `src/main.rs` | `clap` CLI supporting optional `[INPUT [OUTPUT]]` positional arguments and buffered I/O. |
| `tests/cli.rs` | Integration tests for `-u`, `-` stdin handling, and output file creation. |

---

## Design Decisions & Trade-Offs

- **Strict `O(1)` Line Memory:** Keeps only the current group's representative line and counter in memory—never buffers the whole file.
- **Original Casing Preserved Under `-i`:** Compares normalized `current_key` while storing the first-seen `current` string so output retains original casing.
- **POSIX Two-Positional Signature:** Supports `cli-uniq [INPUT [OUTPUT]]`, matching standard shell scripts that redirect output via the second argument.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Single pass over `N` bytes. |
| Space Complexity | `O(L)` | Holds only one line + comparison key at a time. |

---

## Usage & Testing

```bash
cargo build --release
sort logs.txt | ./target/release/cli-uniq -c
./target/release/cli-uniq -d -i input.txt duplicates.txt

make test && make lint
```

---

## Key Engineering Learnings

- **Adjacent-Only Deduplication Enables Infinite Streams:** Because `uniq` expects sorted input, it operates in `O(1)` memory and pairs naturally with `sort` in Unix pipelines.
- **Flushing the Final Group at EOF:** A common off-by-one pitfall in run-length encoders is dropping the trailing run when `read_line` returns `0`; isolating `flush_group` guarantees identical handling mid-stream and at EOF.
