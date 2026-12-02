use std::collections::{BTreeMap, HashMap};

type Entity = u32;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position { x: f32, y: f32 }
#[derive(Debug, Clone, Copy, PartialEq)]
struct Velocity { dx: f32, dy: f32 }
#[derive(Debug, Clone, Copy)]
struct Health(i32);
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Tag { Player, Enemy, Projectile }

#[derive(Default)]
struct World {
    next: Entity,
    positions: HashMap<Entity, Position>,
    velocities: HashMap<Entity, Velocity>,
    health: BTreeMap<Entity, Health>,
    tags: HashMap<Entity, Tag>,
    events: Vec<String>,
}

impl World {
    fn spawn(&mut self) -> EntityBuilder<'_> {
        let id = self.next;
        self.next += 1;
        EntityBuilder { world: self, id }
    }
    fn despawn(&mut self, e: Entity) {
        self.positions.remove(&e);
        self.velocities.remove(&e);
        self.health.remove(&e);
        if let Some(tag) = self.tags.remove(&e) { self.events.push(format!("despawn {e} ({tag:?})")); }
    }
    fn alive(&self) -> Vec<Entity> {
        let mut v: Vec<Entity> = self.tags.keys().copied().collect();
        v.sort_unstable();
        v
    }
}

struct EntityBuilder<'w> { world: &'w mut World, id: Entity }

impl<'w> EntityBuilder<'w> {
    fn with_pos(self, x: f32, y: f32) -> Self { self.world.positions.insert(self.id, Position { x, y }); self }
    fn with_vel(self, dx: f32, dy: f32) -> Self { self.world.velocities.insert(self.id, Velocity { dx, dy }); self }
    fn with_health(self, hp: i32) -> Self { self.world.health.insert(self.id, Health(hp)); self }
    fn tag(self, t: Tag) -> Entity { self.world.tags.insert(self.id, t); self.id }
}

fn movement(w: &mut World, dt: f32) {
    for (e, vel) in w.velocities.iter() {
        if let Some(p) = w.positions.get_mut(e) {
            p.x += vel.dx * dt;
            p.y += vel.dy * dt;
        }
    }
}

fn bounds(w: &mut World) {
    let out: Vec<Entity> = w.alive().into_iter().filter(|e| {
        w.positions.get(e).map_or(false, |p| p.x.abs() > 20.0 || p.y.abs() > 20.0)
    }).collect();
    for e in out { w.despawn(e); }
}

fn collisions(w: &mut World) {
    let projectiles: Vec<(Entity, Position)> = w.alive().into_iter()
        .filter(|e| w.tags[e] == Tag::Projectile).map(|e| (e, w.positions[&e])).collect();
    let targets: Vec<Entity> = w.alive().into_iter().filter(|e| w.tags[e] != Tag::Projectile).collect();
    let mut hits = vec![];
    for (p, pp) in &projectiles {
        for t in &targets {
            let tp = w.positions[t];
            let d2 = (tp.x - pp.x).powi(2) + (tp.y - pp.y).powi(2);
            if d2 < 1.5 { hits.push((*p, *t, d2)); }
        }
    }
    for (p, t, d2) in hits {
        if !w.tags.contains_key(&p) { continue; }
        if let Some(h) = w.health.get_mut(&t) {
            h.0 -= 25;
            w.events.push(format!("hit {} by {} d2={:.3} hp->{}", t, p, d2, h.0));
            if h.0 <= 0 { w.despawn(t); }
        }
        w.despawn(p);
    }
}

fn ai(w: &mut World) {
    let player = w.alive().into_iter().find(|e| w.tags[e] == Tag::Player);
    let Some(player) = player else { return };
    let target = w.positions[&player];
    for e in w.alive() {
        if w.tags[&e] != Tag::Enemy { continue; }
        let p = w.positions[&e];
        let (dx, dy) = (target.x - p.x, target.y - p.y);
        let len = (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
        w.velocities.insert(e, Velocity { dx: dx / len, dy: dy / len });
    }
}

fn main() {
    let mut w = World::default();
    let player = w.spawn().with_pos(0.0, 0.0).with_health(100).tag(Tag::Player);
    w.spawn().with_pos(5.0, 5.0).with_health(50).tag(Tag::Enemy);
    w.spawn().with_pos(-6.0, 2.0).with_health(25).tag(Tag::Enemy);
    let dt = 0.5;
    for tick in 0..12 {
        if tick % 3 == 0 {
            let p = w.positions[&player];
            let id = w.spawn().with_pos(p.x, p.y).with_vel(if tick % 2 == 0 { 4.0 } else { -4.0 }, 1.0).tag(Tag::Projectile);
            w.events.push(format!("tick {tick}: fired {id}"));
        }
        ai(&mut w);
        movement(&mut w, dt);
        collisions(&mut w);
        bounds(&mut w);
        let summary: Vec<String> = w.alive().iter().map(|e| {
            let p = w.positions[e];
            format!("{}:{:?}@({:.2},{:.2})", e, w.tags[e], p.x, p.y)
        }).collect();
        println!("t{:02} {}", tick, summary.join(" "));
    }
    for ev in &w.events { println!("  {}", ev); }
    println!("health: {:?}", w.health);
    let mut counts: BTreeMap<Tag, usize> = BTreeMap::new();
    for t in w.tags.values() { *counts.entry(t.clone()).or_default() += 1; }
    println!("{:?} next id {}", counts, w.next);
}
