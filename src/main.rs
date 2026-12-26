use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_uniq::{UniqOptions, uniq_stream};

#[derive(Parser, Debug)]
#[command(
    name = "cli-uniq",
    version,
    about = "Report or omit adjacent matching lines"
)]
struct Cli {
    /// Prefix lines by the number of occurrences
    #[arg(short = 'c', long = "count")]
    count: bool,

    /// Only print duplicate lines, one for each group
    #[arg(short = 'd', long = "repeated")]
    repeated_only: bool,

    /// Only print unique lines
    #[arg(short = 'u', long = "unique")]
    unique_only: bool,

    /// Ignore differences in case when comparing
    #[arg(short = 'i', long = "ignore-case")]
    ignore_case: bool,

    /// Input file (defaults to stdin or '-')
    input: Option<String>,

    /// Optional output file (defaults to stdout)
    output: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let opts = UniqOptions {
        count: cli.count,
        repeated_only: cli.repeated_only,
        unique_only: cli.unique_only,
        ignore_case: cli.ignore_case,
    };

    let write_res = match &cli.output {
        Some(out_path) => File::create(out_path).and_then(|out_file| {
            let mut writer = BufWriter::new(out_file);
            run_input(cli.input.as_deref(), &mut writer, opts)?;
            writer.flush()
        }),
        None => {
            let stdout = io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            let r = run_input(cli.input.as_deref(), &mut writer, opts);
            let _ = writer.flush();
            r
        }
    };

    match write_res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cli-uniq: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_input<W: Write>(input: Option<&str>, writer: &mut W, opts: UniqOptions) -> io::Result<()> {
    match input {
        None | Some("-") => {
            let stdin = io::stdin();
            uniq_stream(stdin.lock(), writer, opts)
        }
        Some(path) => {
            let file = File::open(path)?;
            uniq_stream(BufReader::new(file), writer, opts)
        }
    }
}
