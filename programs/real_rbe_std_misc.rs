use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

static NTHREADS: i32 = 3;

fn map_reduce(data: &str) -> u32 {
    let mut children = vec![];
    let chunked_data = data.split_whitespace();
    for (i, data_segment) in chunked_data.enumerate() {
        let segment = data_segment.to_string();
        children.push(thread::spawn(move || -> u32 {
            let result = segment.chars().map(|c| c.to_digit(10).expect("should be a digit")).sum();
            let _ = i;
            result
        }));
    }
    let mut intermediate_sums = vec![];
    for child in children {
        let intermediate_sum = child.join().unwrap();
        intermediate_sums.push(intermediate_sum);
    }
    println!("intermediate sums {:?}", intermediate_sums);
    intermediate_sums.iter().sum::<u32>()
}

fn read_lines<P: AsRef<Path>>(filename: P) -> io::Result<io::Lines<BufReader<File>>> {
    let file = File::open(filename)?;
    Ok(BufReader::new(file).lines())
}

fn parse_args(args: &[&str]) -> Result<(String, u32), String> {
    match args {
        [_, cmd, n] => {
            let n: u32 = n.parse().map_err(|e| format!("bad number {n:?}: {e}"))?;
            Ok((cmd.to_string(), n))
        }
        [prog, ..] => Err(format!("usage: {prog} <cmd> <n> (got {} args)", args.len() - 1)),
        [] => Err("no program name".into()),
    }
}

fn main() -> io::Result<()> {
    let data = "86967897737416471853297327050364959
11861322575564723963297542624962850
70856234701860851907960690014725639
38397966707106094172783238747669219";
    println!("Final sum result: {}", map_reduce(data));

    let (tx, rx): (Sender<i32>, Receiver<i32>) = mpsc::channel();
    let mut children = Vec::new();
    for id in 0..NTHREADS {
        let thread_tx = tx.clone();
        let child = thread::spawn(move || {
            thread_tx.send(id).unwrap();
        });
        children.push(child);
    }
    let mut ids = Vec::with_capacity(NTHREADS as usize);
    for _ in 0..NTHREADS {
        ids.push(rx.recv().unwrap());
    }
    for child in children {
        child.join().expect("oops! the child thread panicked");
    }
    ids.sort();
    println!("{:?}", ids);
    drop(tx);
    println!("after all senders dropped: {:?}", rx.recv());

    let path = Path::new(".");
    let _display = path.display();
    let mut new_path = path.join("a").join("b");
    new_path.push("c");
    new_path.push("myfile.tar.gz");
    new_path.set_file_name("package.tgz");
    println!("{} {:?} {:?} {:?}", new_path.display(), new_path.extension(), new_path.file_stem(), new_path.parent());
    let comps: Vec<_> = new_path.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    println!("{comps:?}");
    let p = PathBuf::from("/usr/local/lib/libfoo.so.1");
    println!("{} {} {:?}", p.is_absolute(), p.starts_with("/usr"), p.strip_prefix("/usr/local").map(|q| q.to_path_buf()));
    println!("{:?}", p.ancestors().map(|a| a.to_str().unwrap()).collect::<Vec<_>>());
    let mut with_ext = PathBuf::from("notes/today");
    with_ext.set_extension("md");
    println!("{:?} {}", with_ext, with_ext.with_extension("txt").display());

    let dir = std::env::temp_dir().join(format!("real_rbe_std_misc_{}", std::process::id()));
    fs::create_dir_all(dir.join("sub"))?;
    let hello = dir.join("hello.txt");
    {
        let mut file = File::create(&hello)?;
        file.write_all(b"Hello, world!\nSecond line\n")?;
        writeln!(file, "third line {}", 3)?;
    }
    {
        let mut f = OpenOptions::new().append(true).open(&hello)?;
        f.write_all(b"appended\n")?;
    }
    let s = fs::read_to_string(&hello)?;
    println!("hello.txt contains:\n{}", s);
    if let Ok(lines) = read_lines(&hello) {
        for (n, line) in lines.map_while(Result::ok).enumerate() {
            println!("{:>3}: {}", n + 1, line);
        }
    }
    match File::open(dir.join("missing.txt")) {
        Err(why) => println!("couldn't open missing.txt: {} ({:?})", why, why.kind()),
        Ok(_) => unreachable!(),
    }
    fs::write(dir.join("sub").join("b.txt"), "bee")?;
    fs::copy(&hello, dir.join("sub").join("a.txt"))?;
    let mut names: Vec<String> = fs::read_dir(dir.join("sub"))?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    names.sort();
    println!("sub contains {:?}", names);
    println!("size of a.txt = {}", fs::metadata(dir.join("sub/a.txt"))?.len());
    fs::rename(dir.join("sub/b.txt"), dir.join("sub/c.txt"))?;
    println!("b exists {} c exists {}", dir.join("sub/b.txt").exists(), dir.join("sub/c.txt").is_file());
    fs::remove_file(dir.join("sub/c.txt"))?;
    fs::remove_dir_all(&dir)?;
    println!("cleaned up: {}", !dir.exists());

    for argv in [vec!["prog", "add", "5"], vec!["prog", "add", "x5"], vec!["prog"], vec!["prog", "a", "b", "c"]] {
        match parse_args(&argv) {
            Ok((cmd, n)) => println!("{cmd} {n}"),
            Err(e) => println!("error: {e}"),
        }
    }
    Ok(())
}
