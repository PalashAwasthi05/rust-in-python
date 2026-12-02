use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

struct Yield { remaining: u32 }

impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            Poll::Ready(())
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn yield_now(times: u32) -> Yield { Yield { remaining: times } }

struct CountingWaker { wakes: Mutex<u32> }

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) { self.wake_by_ref(); }
    fn wake_by_ref(self: &Arc<Self>) { *self.wakes.lock().unwrap() += 1; }
}

type Task = Pin<Box<dyn Future<Output = ()>>>;

struct Executor { queue: VecDeque<(usize, Task)> }

impl Executor {
    fn new() -> Self { Executor { queue: VecDeque::new() } }
    fn spawn(&mut self, id: usize, fut: impl Future<Output = ()> + 'static) {
        self.queue.push_back((id, Box::pin(fut)));
    }
    fn run(&mut self) -> u32 {
        let counter = Arc::new(CountingWaker { wakes: Mutex::new(0) });
        let waker = Waker::from(counter.clone());
        let mut cx = Context::from_waker(&waker);
        while let Some((id, mut task)) = self.queue.pop_front() {
            match task.as_mut().poll(&mut cx) {
                Poll::Ready(()) => println!("task {id} finished"),
                Poll::Pending => self.queue.push_back((id, task)),
            }
        }
        let wakes = *counter.wakes.lock().unwrap();
        wakes
    }
}

async fn worker(name: &'static str, steps: u32, log: Rc<RefCell<Vec<String>>>) {
    for step in 0..steps {
        println!("{name} step {step}");
        log.borrow_mut().push(format!("{name}{step}"));
        yield_now(1).await;
    }
}

async fn compute(x: u64) -> Result<u64, String> {
    if x > 10 { return Err(format!("{x} too big")); }
    yield_now(2).await;
    Ok(x * x)
}

async fn sum_squares(xs: Vec<u64>) -> Result<u64, String> {
    let mut total = 0;
    for x in xs {
        total += compute(x).await?;
    }
    Ok(total)
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut exec = Executor::new();
    exec.spawn(1, worker("a", 3, log.clone()));
    exec.spawn(2, worker("b", 2, log.clone()));
    let l = log.clone();
    exec.spawn(3, async move {
        let r = sum_squares(vec![1, 2, 3]).await;
        println!("sum: {:?}", r);
        let e = sum_squares(vec![4, 20]).await;
        println!("err: {:?}", e);
        l.borrow_mut().push("c".to_string());
    });
    let wakes = exec.run();
    println!("wakes: {wakes}");
    println!("log: {:?}", log.borrow());
}
