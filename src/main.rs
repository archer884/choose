use std::io::{self, BufWriter, Read, Write};

use clap::Parser;
use rand::prelude::{IndexedRandom, SliceRandom};
use squirrel_rng::SquirrelRng;

#[derive(Clone, Debug, Parser)]
#[command(author, version)]
struct Args {
    count: Option<usize>,

    /// shuffle and print all items (ignores count)
    #[arg(short, long)]
    shuffle: bool,

    /// exclude lines starting with
    #[arg(short, long)]
    exclude: Option<String>,
}

fn main() {
    match run(&Args::parse()) {
        // A closed pipe (e.g. `choose -s | head`) just means the reader is done.
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {}
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

fn run(args: &Args) -> io::Result<()> {
    let content = read_stdin()?;
    let mut choices: Vec<_> = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter(|line| {
            args.exclude
                .as_deref()
                .is_none_or(|prefix| !line.starts_with(prefix))
        })
        .collect();

    let mut rng = SquirrelRng::new();
    let mut out = BufWriter::new(io::stdout().lock());

    if args.shuffle {
        choices.shuffle(&mut rng);
        for item in choices {
            writeln!(out, "{item}")?;
        }
    } else {
        for &item in choices.sample(&mut rng, args.count.unwrap_or(1)) {
            writeln!(out, "{item}")?;
        }
    }

    out.flush()
}

fn read_stdin() -> io::Result<String> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    Ok(buf)
}
