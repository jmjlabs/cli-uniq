use std::io::{self, BufRead, Write};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UniqOptions {
    pub count: bool,
    pub repeated_only: bool,
    pub unique_only: bool,
    pub ignore_case: bool,
}

pub fn uniq_stream<R: BufRead, W: Write>(
    mut reader: R,
    writer: &mut W,
    opts: UniqOptions,
) -> io::Result<()> {
    let mut line = String::new();
    let mut current: Option<String> = None;
    let mut current_key = String::new();
    let mut run_count: u64 = 0;

    let flush_group = |writer: &mut W, text: &str, count: u64| -> io::Result<()> {
        let should_emit = match (opts.repeated_only, opts.unique_only) {
            (true, true) => false,
            (true, false) => count > 1,
            (false, true) => count == 1,
            (false, false) => true,
        };
        if !should_emit {
            return Ok(());
        }
        if opts.count {
            writeln!(writer, "{count:>7} {text}")
        } else {
            writeln!(writer, "{text}")
        }
    };

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let text = line.trim_end_matches(&['\r', '\n'][..]);
        let key = if opts.ignore_case {
            text.to_lowercase()
        } else {
            text.to_string()
        };

        match &current {
            Some(prev_text) if key == current_key => {
                let _ = prev_text;
                run_count += 1;
            }
            Some(prev_text) => {
                flush_group(writer, prev_text, run_count)?;
                current = Some(text.to_string());
                current_key = key;
                run_count = 1;
            }
            None => {
                current = Some(text.to_string());
                current_key = key;
                run_count = 1;
            }
        }
    }

    if let Some(last_text) = current {
        flush_group(writer, &last_text, run_count)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn counts_adjacent_duplicates() {
        let input = "apple\napple\nbanana\napple\n";
        let mut out = Vec::new();
        let opts = UniqOptions {
            count: true,
            ..Default::default()
        };
        uniq_stream(Cursor::new(input), &mut out, opts).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "      2 apple\n      1 banana\n      1 apple\n"
        );
    }

    #[test]
    fn filters_unique_and_repeated_with_ignore_case() {
        let input = "Foo\nfoo\nBar\n";
        let mut out = Vec::new();
        let opts = UniqOptions {
            repeated_only: true,
            ignore_case: true,
            ..Default::default()
        };
        uniq_stream(Cursor::new(input), &mut out, opts).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "Foo\n");
    }
}
