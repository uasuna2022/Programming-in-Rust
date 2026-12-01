use std::borrow::Cow;
use std::cell::{Cell, LazyCell, OnceCell, RefCell};
use std::collections::VecDeque;
use std::fs;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

#[derive(Default)]
pub struct AustroHungarianGreeter {
    count: Cell<usize>,
}

impl AustroHungarianGreeter {
    pub fn new() -> Self {
        Self {
            count: Cell::new(0),
        }
    }

    pub fn greet(&self) -> &'static str {
        let current = self.count.get();
        self.count.set(current + 1);

        match current % 3 {
            0 => "Es lebe der Kaiser!",
            1 => "Möge uns der Kaiser schützen!",
            _ => "Éljen Ferenc József császár!",
        }
    }
}

impl Drop for AustroHungarianGreeter {
    fn drop(&mut self) {
        println!("Ich habe {} mal gegrüßt", self.count.get());
    }
}

pub enum HeapOrStack<T> {
    Stack(T),
    Heap(Box<T>),
}

impl<T> Deref for HeapOrStack<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Stack(value) => value,
            Self::Heap(boxed) => boxed,
        }
    }
}

impl<T> DerefMut for HeapOrStack<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Stack(value) => value,
            Self::Heap(boxed) => boxed,
        }
    }
}

pub fn canon_head<'a>(xs: &'a VecDeque<i32>) -> Option<Cow<'a, VecDeque<i32>>> {
    match xs.front() {
        None => Some(Cow::Borrowed(xs)),
        Some(&head) if head % 2 != 0 => Some(Cow::Borrowed(xs)),
        Some(_) => {
            let pos = xs.iter().position(|&x| x % 2 != 0)?;
            let mut owned = xs.clone();
            owned.rotate_left(pos);
            Some(Cow::Owned(owned))
        }
    }
}

#[derive(Default)]
pub struct CachedFile {
    cache: OnceCell<String>,
}

impl CachedFile {
    pub fn new() -> Self {
        Self {
            cache: OnceCell::new(),
        }
    }

    pub fn get(&self, path: &Path) -> &str {
        self.cache.get_or_init(|| fs::read_to_string(path).expect("failed to read file"))
    }

    pub fn try_get(&self) -> Option<&str> {
        self.cache.get().map(|s| s.as_str()) // here map is like match for Some(s) / None
    }
}

type LazyFileContent = LazyCell<String, Box<dyn FnOnce() -> String>>;

#[derive(Clone)]
pub struct SharedFile {
    file: Rc<LazyFileContent>,
}

impl SharedFile {
    pub fn new(path: PathBuf) -> Self {
        Self {
            file: Rc::new(LazyCell::new(Box::new(move || {
                fs::read_to_string(&path).expect("failed to read file")
            }))),
        }
    }

    pub fn get(&self) -> &str {
        &self.file
    }
}

#[derive(Default)]
pub struct Vertex {
    pub out_edges_owned: Vec<Rc<RefCell<Vertex>>>,
    pub out_edges: Vec<Weak<RefCell<Vertex>>>,
    pub data: i32,
}

impl Vertex {
    pub fn new() -> Self {
        Self {
            out_edges_owned: Vec::new(),
            out_edges: Vec::new(),
            data: 0,
        }
    }

    pub fn create_neighbour(&mut self) -> Rc<RefCell<Vertex>> {
        let neighbour = Rc::new(RefCell::new(Vertex::new()));
        self.out_edges_owned.push(Rc::clone(&neighbour));
        neighbour
    }

    pub fn link_to(&mut self, other: &Rc<RefCell<Vertex>>) {
        self.out_edges.push(Rc::downgrade(other));
    }

    pub fn all_neighbours(&self) -> Vec<Weak<RefCell<Vertex>>> {
        let mut neighbours: Vec<Weak<RefCell<Vertex>>> =
            self.out_edges_owned.iter().map(Rc::downgrade).collect();
        neighbours.extend(self.out_edges.iter().cloned());
        neighbours
    }
}

pub fn cycle(n: usize) -> Rc<RefCell<Vertex>> {
    assert!(n > 0, "cycle length must be positive");

    let start = Rc::new(RefCell::new(Vertex::new()));
    let mut current = Rc::clone(&start);

    for i in 1..n {
        let next = current.borrow_mut().create_neighbour();
        next.borrow_mut().data = i as i32;
        current = next;
    }

    current.borrow_mut().link_to(&start);
    start
}

fn main() {
    let greeter = AustroHungarianGreeter::new();
    for _ in 1..=5 {
        println!("{}", greeter.greet());
    }

    let mut stack_val = HeapOrStack::Stack(String::from("Some string on the stack"));
    let mut heap_val = HeapOrStack::Heap(Box::new(String::from("Some string on the heap")));
    stack_val.push('!');
    heap_val.push('!');
    println!("{} (len={}), {} (len={})", *stack_val, stack_val.len(), *heap_val, heap_val.len());

    let q1 = VecDeque::from([3, 2, 4]);
    let q2 = VecDeque::from([2, 4, 5, 6]);
    println!("canon_head q1: {:?}", canon_head(&q1));
    println!("canon_head q2: {:?}", canon_head(&q2));

    let cached = CachedFile::new();
    println!("cached before get: {:?}", cached.try_get());
    let cargo_toml = cached.get(Path::new("Cargo.toml"));
    println!("cached len: {}, try_get is_some: {}", cargo_toml.len(), cached.try_get().is_some());

    let shared = SharedFile::new(PathBuf::from("Cargo.toml"));
    let shared_clone = shared.clone();
    println!("shared same ptr: {}", std::ptr::eq(shared.get(), shared_clone.get()));

    let start = cycle(3);
    let mut curr = Rc::clone(&start);
    for _ in 1..=3 {
        print!("v{} -> ", curr.borrow().data);
        let next = curr.borrow().all_neighbours()[0].upgrade().unwrap();
        curr = next;
    }
    println!("v{}", curr.borrow().data);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::fs;
    use std::path::PathBuf;
    use std::rc::{Rc, Weak};

    #[test]
    fn test_greeter_rotates_greetings() {
        let greeter = AustroHungarianGreeter::new();
        assert_eq!(greeter.greet(), "Es lebe der Kaiser!");
        assert_eq!(greeter.greet(), "Möge uns der Kaiser schützen!");
        assert_eq!(greeter.greet(), "Éljen Ferenc József császár!");
        assert_eq!(greeter.greet(), "Es lebe der Kaiser!");
        assert_eq!(greeter.greet(), "Möge uns der Kaiser schützen!");
    }

    #[test]
    fn test_greeters_are_independent() {
        let first = AustroHungarianGreeter::new();
        let second = AustroHungarianGreeter::new();
        first.greet();
        first.greet();
        assert_eq!(second.greet(), "Es lebe der Kaiser!");
        assert_eq!(first.greet(), "Éljen Ferenc József császár!");
    }

    #[test]
    fn test_heap_or_stack_deref() {
        fn length(s: &str) -> usize {
            s.len()
        }

        let stack = HeapOrStack::Stack(String::from("abc"));
        let heap = HeapOrStack::Heap(Box::new(String::from("abcd")));
        assert_eq!(stack.len(), 3);
        assert_eq!(heap.len(), 4);
        assert_eq!(length(&stack), 3);
        assert_eq!(&*heap, "abcd");
    }

    #[test]
    fn test_heap_or_stack_deref_mut() {
        let mut stack = HeapOrStack::Stack(vec![1, 2]);
        let mut heap = HeapOrStack::Heap(Box::new(vec![1, 2]));
        stack.push(3);
        heap.push(3);
        heap[0] = 10;
        assert_eq!(*stack, [1, 2, 3]);
        assert_eq!(*heap, [10, 2, 3]);
    }

    #[test]
    fn test_canon_head_borrows_when_head_is_odd() {
        let xs = VecDeque::from([3, 2, 4]);
        match canon_head(&xs) {
            Some(Cow::Borrowed(head)) => assert!(std::ptr::eq(head, &xs)),
            _ => panic!("expected Some(Cow::Borrowed(_))"),
        }
    }

    #[test]
    fn test_canon_head_borrows_when_empty() {
        let xs = VecDeque::new();
        assert!(matches!(canon_head(&xs), Some(Cow::Borrowed(_))));
    }

    fn is_rotation_of(rotated: &VecDeque<i32>, original: &VecDeque<i32>) -> bool {
        (0..original.len()).any(|k| {
            let mut candidate = original.clone();
            candidate.rotate_left(k);
            candidate == *rotated
        })
    }

    #[test]
    fn test_canon_head_rotates() {
        let xs = VecDeque::from([2, 4, 5, 6, 7]);
        match canon_head(&xs) {
            Some(Cow::Owned(rotated)) => {
                assert!(is_rotation_of(&rotated, &xs));
                assert_eq!(rotated[0] % 2, 1);
            }
            _ => panic!("expected Some(Cow::Owned(_))"),
        }
    }

    #[test]
    fn test_canon_head_all_even() {
        let xs = VecDeque::from([2, 4, 6]);
        assert!(canon_head(&xs).is_none());
    }

    fn test_file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("lab8-{}-{name}", std::process::id()))
    }

    #[test]
    fn test_cached_file_reads_once() {
        let path = test_file("cached");
        fs::write(&path, "first").unwrap();

        let cached = CachedFile::new();
        assert_eq!(cached.try_get(), None);
        assert_eq!(cached.get(&path), "first");

        fs::write(&path, "second").unwrap();
        assert_eq!(cached.get(&path), "first");
        assert_eq!(cached.try_get(), Some("first"));
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_shared_file_reads_lazily() {
        let path = test_file("lazy");
        let _ = fs::remove_file(&path);

        // The file does not exist yet when the object is created.
        let shared = SharedFile::new(path.clone());
        fs::write(&path, "contents").unwrap();
        assert_eq!(shared.get(), "contents");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_shared_file_clones_share_buffer() {
        let path = test_file("shared");
        fs::write(&path, "first").unwrap();

        let original = SharedFile::new(path.clone());
        let copy = original.clone();
        assert_eq!(copy.get(), "first");

        fs::write(&path, "second").unwrap();
        assert_eq!(original.get(), "first");
        assert!(std::ptr::eq(original.get(), copy.get()));
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_vertex_new() {
        let v = Vertex::new();
        assert_eq!(v.data, 0);
        assert!(v.out_edges_owned.is_empty());
        assert!(v.out_edges.is_empty());
        assert!(v.all_neighbours().is_empty());
    }

    #[test]
    fn test_vertex_create_neighbour_and_link_to() {
        let root = Rc::new(RefCell::new(Vertex::new()));
        let child = root.borrow_mut().create_neighbour();
        assert_eq!(child.borrow().data, 0);
        assert_eq!(root.borrow().out_edges_owned.len(), 1);
        assert!(Rc::ptr_eq(&root.borrow().out_edges_owned[0], &child));

        child.borrow_mut().link_to(&root);
        assert_eq!(child.borrow().out_edges.len(), 1);
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1);

        let neighbours = child.borrow().all_neighbours();
        assert_eq!(neighbours.len(), 1);
        assert!(Rc::ptr_eq(&neighbours[0].upgrade().unwrap(), &root));
    }

    #[test]
    fn test_vertex_all_neighbours_includes_owned_and_linked() {
        let root = Rc::new(RefCell::new(Vertex::new()));
        let a = root.borrow_mut().create_neighbour();
        let b = root.borrow_mut().create_neighbour();
        let other = Rc::new(RefCell::new(Vertex::new()));
        root.borrow_mut().link_to(&other);

        let neighbours = root.borrow().all_neighbours();
        assert_eq!(neighbours.len(), 3);
        for expected in [&a, &b, &other] {
            assert!(neighbours.iter().any(|w| Rc::ptr_eq(&w.upgrade().unwrap(), expected)));
        }
    }

    /// Follows the only edge of a vertex in a cycle.
    fn next(vertex: &Rc<RefCell<Vertex>>) -> Rc<RefCell<Vertex>> {
        let neighbours = vertex.borrow().all_neighbours();
        assert_eq!(neighbours.len(), 1);
        neighbours[0].upgrade().unwrap()
    }

    #[test]
    fn test_cycle_visits_all_vertices_in_order() {
        let start = cycle(5);
        let first = start.borrow().data;
        let mut current = Rc::clone(&start);
        for i in 0..5 {
            assert_eq!(current.borrow().data, (first + i) % 5);
            current = next(&current);
        }
        assert!(Rc::ptr_eq(&current, &start));
    }

    #[test]
    fn test_cycle_of_one() {
        let start = cycle(1);
        assert_eq!(start.borrow().data, 0);
        assert!(Rc::ptr_eq(&next(&start), &start));
    }

    #[test]
    fn test_cycle_does_not_leak() {
        let start = cycle(4);
        let mut weaks: Vec<Weak<RefCell<Vertex>>> = Vec::new();
        let mut current = Rc::clone(&start);
        for _ in 0..4 {
            weaks.push(Rc::downgrade(&current));
            current = next(&current);
        }
        drop(current);
        drop(start);
        assert!(weaks.iter().all(|w| w.upgrade().is_none()));
    }
}
