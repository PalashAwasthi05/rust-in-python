use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

struct SharedState { completed: bool, polls: u32, waker: Option<Waker> }

struct Flag { state: Arc<Mutex<SharedState>>, name: &'static str }

impl Future for Flag {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let mut state = self.state.lock().unwrap();
        state.polls += 1;
        if state.completed {
            println!("{} ready after {} polls", self.name, state.polls);
            Poll::Ready(state.polls)
        } else {
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

struct Task {
    id: usize,
    future: Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>,
    sender: SyncSender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        let cloned = self.clone();
        self.sender.send(cloned).expect("queue full");
    }
}

struct Executor { ready: Receiver<Arc<Task>> }

#[derive(Clone)]
struct Spawner { sender: SyncSender<Arc<Task>>, next: Arc<Mutex<usize>> }

impl Spawner {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        let mut next = self.next.lock().unwrap();
        *next += 1;
        let task = Arc::new(Task { id: *next, future: Mutex::new(Some(Box::pin(future))), sender: self.sender.clone() });
        self.sender.send(task).expect("queue full");
    }
}

impl Executor {
    fn run(&self) {
        while let Ok(task) = self.ready.recv() {
            let mut slot = task.future.lock().unwrap();
            if let Some(mut future) = slot.take() {
                let waker = Waker::from(task.clone());
                let context = &mut Context::from_waker(&waker);
                println!("polling task {}", task.id);
                if future.as_mut().poll(context).is_pending() {
                    *slot = Some(future);
                }
            }
        }
    }
}

fn main() {
    let (sender, ready) = sync_channel(100);
    let executor = Executor { ready };
    let spawner = Spawner { sender, next: Arc::new(Mutex::new(0)) };
    let state = Arc::new(Mutex::new(SharedState { completed: false, polls: 0, waker: None }));
    let flag_state = state.clone();
    spawner.spawn(async move {
        println!("waiter started");
        let polls = Flag { state: flag_state, name: "flag" }.await;
        println!("waiter done ({polls})");
    });
    let trigger = state.clone();
    spawner.spawn(async move {
        println!("trigger running");
        let mut guard = trigger.lock().unwrap();
        guard.completed = true;
        if let Some(waker) = guard.waker.take() {
            println!("waking waiter");
            waker.wake();
        }
    });
    drop(spawner);
    executor.run();
    println!("all done");
}
