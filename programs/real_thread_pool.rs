use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() -> String + Send + 'static>;

enum Message {
    NewJob(usize, Job),
    Terminate,
}

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Message>>,
    next_id: usize,
}

#[derive(Debug)]
pub struct PoolCreationError(String);

impl ThreadPool {
    pub fn build(size: usize, results: mpsc::Sender<(usize, usize, String)>) -> Result<ThreadPool, PoolCreationError> {
        if size == 0 {
            return Err(PoolCreationError("pool size must be positive".to_string()));
        }
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver), results.clone()));
        }
        Ok(ThreadPool { workers, sender: Some(sender), next_id: 0 })
    }

    pub fn execute<F>(&mut self, f: F)
    where
        F: FnOnce() -> String + Send + 'static,
    {
        let job = Box::new(f);
        self.next_id += 1;
        self.sender.as_ref().unwrap().send(Message::NewJob(self.next_id, job)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        for _ in &self.workers {
            self.sender.as_ref().unwrap().send(Message::Terminate).unwrap();
        }
        drop(self.sender.take());
        let mut handled = Vec::new();
        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                handled.push((worker.id, thread.join().unwrap()));
            }
        }
        let total: usize = handled.iter().map(|(_, n)| n).sum();
        println!("Shutting down {} workers, {} jobs handled", handled.len(), total);
    }
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<usize>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Message>>>, results: mpsc::Sender<(usize, usize, String)>) -> Worker {
        let thread = thread::spawn(move || {
            let mut handled = 0;
            loop {
                let message = receiver.lock().unwrap().recv();
                match message {
                    Ok(Message::NewJob(job_id, job)) => {
                        let out = job();
                        handled += 1;
                        results.send((job_id, id, out)).unwrap();
                    }
                    Ok(Message::Terminate) | Err(_) => break,
                }
            }
            handled
        });
        Worker { id, thread: Some(thread) }
    }
}

fn fib(n: u64) -> u64 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

fn main() {
    println!("{:?}", ThreadPool::build(0, mpsc::channel().0).err());
    let (tx, rx) = mpsc::channel();
    {
        let mut pool = ThreadPool::build(3, tx).unwrap();
        let requests = ["/", "/sleep", "/about", "/missing", "/", "/fib/15", "/fib/10"];
        for path in requests {
            let path = path.to_string();
            pool.execute(move || {
                let (status, body) = match path.as_str() {
                    "/" => ("HTTP/1.1 200 OK", "hello".to_string()),
                    "/sleep" => ("HTTP/1.1 200 OK", "slept".to_string()),
                    "/about" => ("HTTP/1.1 200 OK", "about us".to_string()),
                    p if p.starts_with("/fib/") => {
                        let n: u64 = p["/fib/".len()..].parse().unwrap();
                        ("HTTP/1.1 200 OK", fib(n).to_string())
                    }
                    _ => ("HTTP/1.1 404 NOT FOUND", "oops".to_string()),
                };
                format!("{status}\r\nContent-Length: {}\r\n\r\n{body}", body.len())
            });
        }
    }
    let mut results: Vec<(usize, usize, String)> = rx.iter().collect();
    results.sort_by_key(|r| r.0);
    for (job, _worker, response) in &results {
        let first = response.lines().next().unwrap_or("");
        let body = response.split("\r\n\r\n").nth(1).unwrap_or("");
        println!("job {job}: {first} -> {body:?}");
    }
    let counter = Arc::new(Mutex::new(0u64));
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..100 {
                    *counter.lock().unwrap() += i;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("Result: {}", *counter.lock().unwrap());
    let (tx, rx) = mpsc::sync_channel::<String>(2);
    let producer = thread::spawn(move || {
        for word in ["hi", "from", "the", "thread"] {
            tx.send(word.to_uppercase()).unwrap();
        }
    });
    let got: Vec<String> = rx.into_iter().collect();
    producer.join().unwrap();
    println!("{}", got.join(" "));
}
