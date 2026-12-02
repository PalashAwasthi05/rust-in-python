mod dynamic {
    pub struct Post {
        state: Option<Box<dyn State>>,
        content: String,
        approvals: u32,
    }

    impl Post {
        pub fn new() -> Post {
            Post { state: Some(Box::new(Draft {})), content: String::new(), approvals: 0 }
        }

        pub fn add_text(&mut self, text: &str) {
            if self.state.as_ref().unwrap().can_edit() {
                self.content.push_str(text);
            }
        }

        pub fn content(&self) -> &str {
            self.state.as_ref().unwrap().content(self)
        }

        pub fn status(&self) -> &'static str {
            self.state.as_ref().map(|s| s.name()).unwrap_or("?")
        }

        pub fn request_review(&mut self) {
            if let Some(s) = self.state.take() {
                self.state = Some(s.request_review())
            }
        }

        pub fn reject(&mut self) {
            if let Some(s) = self.state.take() {
                self.approvals = 0;
                self.state = Some(s.reject())
            }
        }

        pub fn approve(&mut self) {
            if let Some(s) = self.state.take() {
                self.approvals += 1;
                self.state = Some(s.approve(self.approvals))
            }
        }
    }

    trait State {
        fn request_review(self: Box<Self>) -> Box<dyn State>;
        fn approve(self: Box<Self>, approvals: u32) -> Box<dyn State>;
        fn reject(self: Box<Self>) -> Box<dyn State>;
        fn name(&self) -> &'static str;
        fn can_edit(&self) -> bool {
            false
        }
        fn content<'a>(&self, _post: &'a Post) -> &'a str {
            ""
        }
    }

    struct Draft {}
    struct PendingReview {}
    struct Published {}

    impl State for Draft {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            Box::new(PendingReview {})
        }
        fn approve(self: Box<Self>, _: u32) -> Box<dyn State> {
            self
        }
        fn reject(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn name(&self) -> &'static str {
            "draft"
        }
        fn can_edit(&self) -> bool {
            true
        }
    }

    impl State for PendingReview {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn approve(self: Box<Self>, approvals: u32) -> Box<dyn State> {
            if approvals >= 2 { Box::new(Published {}) } else { self }
        }
        fn reject(self: Box<Self>) -> Box<dyn State> {
            Box::new(Draft {})
        }
        fn name(&self) -> &'static str {
            "pending"
        }
    }

    impl State for Published {
        fn request_review(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn approve(self: Box<Self>, _: u32) -> Box<dyn State> {
            self
        }
        fn reject(self: Box<Self>) -> Box<dyn State> {
            self
        }
        fn name(&self) -> &'static str {
            "published"
        }
        fn content<'a>(&self, post: &'a Post) -> &'a str {
            &post.content
        }
    }
}

mod typed {
    pub struct Post {
        content: String,
    }

    pub struct DraftPost {
        content: String,
    }

    pub struct PendingReviewPost {
        content: String,
    }

    impl Post {
        pub fn new() -> DraftPost {
            DraftPost { content: String::new() }
        }
        pub fn content(&self) -> &str {
            &self.content
        }
    }

    impl DraftPost {
        pub fn add_text(&mut self, text: &str) {
            self.content.push_str(text);
        }
        pub fn request_review(self) -> PendingReviewPost {
            PendingReviewPost { content: self.content }
        }
    }

    impl PendingReviewPost {
        pub fn approve(self) -> Post {
            Post { content: self.content }
        }
        pub fn reject(self) -> DraftPost {
            DraftPost { content: self.content }
        }
    }
}

fn main() {
    let mut post = dynamic::Post::new();
    post.add_text("I ate a salad for lunch today");
    println!("[{}] {:?}", post.status(), post.content());
    post.request_review();
    post.add_text(" (edited)");
    println!("[{}] {:?}", post.status(), post.content());
    post.approve();
    println!("[{}] {:?}", post.status(), post.content());
    post.reject();
    println!("[{}] {:?}", post.status(), post.content());
    post.add_text(", and soup");
    post.request_review();
    post.approve();
    post.approve();
    println!("[{}] {:?}", post.status(), post.content());
    post.reject();
    println!("[{}] {:?}", post.status(), post.content());

    let mut draft = typed::Post::new();
    draft.add_text("Typed states");
    let pending = draft.request_review();
    let mut back = pending.reject();
    back.add_text(" are checked at compile time");
    let published = back.request_review().approve();
    println!("{}", published.content());

    let mut posts: Vec<dynamic::Post> = (0..4).map(|_| dynamic::Post::new()).collect();
    for (i, p) in posts.iter_mut().enumerate() {
        p.add_text(&format!("post #{i}"));
        for _ in 0..i {
            p.request_review();
            p.approve();
        }
    }
    let summary: Vec<String> = posts.iter().map(|p| format!("{}:{}", p.status(), p.content().len())).collect();
    println!("{}", summary.join(", "));
}
