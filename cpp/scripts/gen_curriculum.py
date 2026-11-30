#!/usr/bin/env python3
"""Generate MasterCoder C++ curriculum modules (labs + LESSON.md). Run from cpp/."""
from __future__ import annotations

import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CXX_STD = "c++20"

# ---------------------------------------------------------------------------
# Module definitions: (dir, title, outcome, labs[(id, slug, title)])
# ---------------------------------------------------------------------------
MODULES = [
    ("00-value-semantics", "Value Semantics", "Copy, assign, value categories, equality"),
    ("01-raii-ownership", "RAII & Ownership", "Destructors, unique ownership, scope guards"),
    ("02-oop-virtual", "OOP & Virtual Dispatch", "Slicing, override, interfaces"),
    ("03-templates", "Templates", "Generics, specialization, concepts"),
    ("04-stl", "STL Containers & Algorithms", "vector/map, algorithms, iterators"),
    ("05-smart-pointers", "Smart Pointers", "unique_ptr, shared_ptr, weak_ptr"),
    ("06-exceptions", "Exceptions & Error Handling", "Safety guarantees, noexcept, expected"),
    ("07-concurrency", "Concurrency", "mutex, atomics, condition_variable"),
    ("08-move-semantics", "Move Semantics", "Rule of Five, perfect forwarding"),
    ("09-architecture-solid", "Architecture & SOLID", "Ports, OCP, ISP in C++"),
    ("10-design-patterns", "Design Patterns", "Builder, type erasure, CRTP"),
    ("11-ranges-fp", "Ranges & Functional Style", "views, transforms, pure core"),
    ("12-xp-testing", "XP & Testing", "TDD, refactor under tests"),
    ("13-production-issues", "Production Issues", "Partial failure, retry, budgets"),
    ("14-cmake-toolchain", "CMake & Toolchain", "options, warnings, sanitizers"),
    ("15-security", "Security", "Bounds, overflow, secret hygiene"),
    ("16-library-delivery", "Library Delivery", "ABI, exports, semver headers"),
]

LABS: dict[str, list[tuple[str, str, str]]] = {
    "00-value-semantics": [
        ("00-01", "copy_assign", "Copy vs assignment vs identity"),
        ("00-02", "value_categories", "lvalue / rvalue / value categories"),
    ],
    "01-raii-ownership": [
        ("01-01", "scope_guard", "ScopeGuard RAII"),
        ("01-02", "unique_buffer", "Owning buffer with destructor"),
    ],
    "02-oop-virtual": [
        ("02-01", "virtual_dispatch", "Virtual dispatch vs slicing"),
        ("02-02", "interfaces", "Pure interface + override"),
    ],
    "03-templates": [
        ("03-01", "class_templates", "Function & class templates"),
        ("03-02", "concepts_specialization", "Specialization / concepts"),
    ],
    "04-stl": [
        ("04-01", "containers_algos", "Containers + algorithms"),
        ("04-02", "custom_iterator", "Minimal input iterator"),
    ],
    "05-smart-pointers": [
        ("05-01", "unique_ptr", "unique_ptr + custom deleter"),
        ("05-02", "shared_weak", "shared_ptr / weak_ptr cycles"),
    ],
    "06-exceptions": [
        ("06-01", "exception_safety", "Basic / strong safety"),
        ("06-02", "expected_style", "Result/expected error style"),
    ],
    "07-concurrency": [
        ("07-01", "mutex_guard", "mutex + lock_guard"),
        ("07-02", "cv_atomics", "condition_variable + atomics"),
    ],
    "08-move-semantics": [
        ("08-01", "rule_of_five", "Move ctor / assign / Rule of Five"),
        ("08-02", "perfect_forward", "Perfect forwarding wrapper"),
    ],
    "09-architecture-solid": [
        ("09-01", "srp_dip", "SRP + DIP with abstract ports"),
        ("09-02", "ocp_isp", "OCP strategy + ISP"),
    ],
    "10-design-patterns": [
        ("10-01", "builder", "Fluent builder"),
        ("10-02", "type_erasure", "Type erasure / any-callable"),
    ],
    "11-ranges-fp": [
        ("11-01", "ranges_pipeline", "Ranges / algorithm pipeline"),
        ("11-02", "pure_transform", "Pure transform + impure edge"),
    ],
    "12-xp-testing": [
        ("12-01", "tdd_fizzbuzz", "TDD fizzbuzz"),
        ("12-02", "refactor_legacy", "Refactor legacy under tests"),
    ],
    "13-production-issues": [
        ("13-01", "partial_failure", "Batch settle / partial failure"),
        ("13-02", "retry_backoff", "Retry + budget"),
    ],
    "14-cmake-toolchain": [
        ("14-01", "compile_features", "Feature detection helpers"),
        ("14-02", "warning_hygiene", "Warning / assert hygiene"),
    ],
    "15-security": [
        ("15-01", "untrusted_parse", "Parse untrusted input safely"),
        ("15-02", "overflow_secrets", "Overflow checks + secret scrub"),
    ],
    "16-library-delivery": [
        ("16-01", "export_surface", "Minimal public surface"),
        ("16-02", "semver_abi", "Semver / ABI notes in code"),
    ],
}


def lesson_md(mod_dir: str, title: str, outcome: str, labs: list) -> str:
    lab_lines = "\n".join(f"- `{lid}` — {ltitle}" for lid, _, ltitle in labs)
    return f"""# {mod_dir[:2]} — {title} (expert floor)

If you cannot explain these ideas without looking at docs, you do not own this layer of C++.

## Outcome

{outcome}

## Mental model

Study the labs top-to-bottom. Predict lifetimes, ownership, and failure modes **before** you run.

## Labs

{lab_lines}

```bash
make lab LAB={labs[0][0]}
# or: ./scripts/run-lab.sh {labs[0][0]}
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What invariant does this module encode that raw C would leave unchecked?
2. What is the cheapest wrong abstraction here (YAGNI)?
3. How would this fail in production under load or bad input?
"""


# ============================================================================
# Lab source generators — complete implementations
# ============================================================================

def hdr(lab_id: str, title: str, why: str, example: str) -> str:
    return f"""// Lab {lab_id} — {title}
//
// **WHY:** {why}
//
// **WORKED EXAMPLE:** {example}
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
"""


def lab_00_01() -> str:
    return hdr(
        "00-01",
        "Copy vs assignment vs identity",
        "C++ value semantics: copy constructs a new object; assignment mutates an existing one. Identity (`this`) differs from equality of values.",
        "`Point a{1,2}; Point b = a;` copies; `a = b` assigns. Counters prove ctor vs assign paths.",
    ) + r"""
#include "mc_test.hpp"

#include <utility>

struct Point {
  int x{};
  int y{};
  static int copies;
  static int assigns;

  Point() = default;
  Point(int x_, int y_) : x(x_), y(y_) {}

  Point(const Point& o) : x(o.x), y(o.y) { ++copies; }

  Point& operator=(const Point& o) {
    // Self-assignment must be safe (a = a).
    if (this == &o) {
      return *this;
    }
    x = o.x;
    y = o.y;
    ++assigns;
    return *this;
  }

  bool operator==(const Point& o) const { return x == o.x && y == o.y; }
};

int Point::copies = 0;
int Point::assigns = 0;

/// Translate by value — returns a new Point (copy or NRVO).
Point translate(Point p, int dx, int dy) {
  p.x += dx;
  p.y += dy;
  return p;
}

MC_TEST(copy_construct_increments) {
  Point::copies = 0;
  Point::assigns = 0;
  Point a{1, 2};
  Point b = a;  // copy ctor
  MC_REQUIRE_EQ(b.x, 1);
  MC_REQUIRE_EQ(Point::copies, 1);
  MC_REQUIRE_EQ(Point::assigns, 0);
}

MC_TEST(assignment_increments) {
  Point::copies = 0;
  Point::assigns = 0;
  Point a{1, 2};
  Point b{9, 9};
  b = a;
  MC_REQUIRE(b == a);
  MC_REQUIRE_EQ(Point::assigns, 1);
}

MC_TEST(self_assignment_safe) {
  Point::assigns = 0;
  Point a{3, 4};
  a = a;
  MC_REQUIRE_EQ(a.x, 3);
  MC_REQUIRE_EQ(a.y, 4);
}

MC_TEST(translate_by_value) {
  Point a{0, 0};
  Point b = translate(a, 5, -1);
  MC_REQUIRE_EQ(a.x, 0);  // original unchanged
  MC_REQUIRE_EQ(b.x, 5);
  MC_REQUIRE_EQ(b.y, -1);
}

MC_RUN_ALL()
"""


def lab_00_02() -> str:
    return hdr(
        "00-02",
        "lvalue / rvalue / value categories",
        "Expressions have value categories. Overload resolution picks `&` vs `&&`. Moving from an rvalue steals resources; naming an object makes it an lvalue again.",
        "`sink(std::move(s))` binds to `&&`; `sink(s)` binds to `&` when both exist.",
    ) + r"""
#include "mc_test.hpp"

#include <string>
#include <utility>

enum class Bound { Lvalue, Rvalue };

Bound classify(std::string&) { return Bound::Lvalue; }
Bound classify(std::string&&) { return Bound::Rvalue; }

/// Consume by rvalue-ref — steals the buffer when possible.
std::string sink(std::string&& s) {
  // After move-from, `s` is valid but unspecified — we return the stolen value.
  return std::move(s);
}

/// Prefer const-ref when you only read.
std::size_t len_of(const std::string& s) { return s.size(); }

MC_TEST(named_is_lvalue) {
  std::string s = "hi";
  MC_REQUIRE(classify(s) == Bound::Lvalue);
}

MC_TEST(temporary_is_rvalue) {
  MC_REQUIRE(classify(std::string("tmp")) == Bound::Rvalue);
}

MC_TEST(move_casts_to_rvalue) {
  std::string s = "owned";
  MC_REQUIRE(classify(std::move(s)) == Bound::Rvalue);
  // `s` still named and usable as empty/unspecified string.
  (void)s;
}

MC_TEST(sink_steals) {
  std::string s = "payload";
  std::string out = sink(std::move(s));
  MC_REQUIRE_EQ(out, std::string("payload"));
}

MC_TEST(const_ref_binds_temporary) {
  MC_REQUIRE_EQ(len_of(std::string("abc")), 3u);
}

MC_RUN_ALL()
"""


def lab_01_01() -> str:
    return hdr(
        "01-01",
        "ScopeGuard RAII",
        "RAII ties resource lifetime to scope. A ScopeGuard runs cleanup in the destructor — even on exception unwind — unless dismissed.",
        "`guard` increments a counter on leave; `dismiss()` skips cleanup.",
    ) + r"""
#include "mc_test.hpp"

#include <functional>
#include <utility>

class ScopeGuard {
 public:
  explicit ScopeGuard(std::function<void()> f) : fn_(std::move(f)), active_(true) {}

  ~ScopeGuard() {
    if (active_ && fn_) {
      fn_();
    }
  }

  ScopeGuard(const ScopeGuard&) = delete;
  ScopeGuard& operator=(const ScopeGuard&) = delete;

  ScopeGuard(ScopeGuard&& o) noexcept : fn_(std::move(o.fn_)), active_(o.active_) {
    o.active_ = false;
  }

  void dismiss() noexcept { active_ = false; }

 private:
  std::function<void()> fn_;
  bool active_;
};

MC_TEST(runs_on_scope_exit) {
  int n = 0;
  {
    ScopeGuard g([&] { ++n; });
    MC_REQUIRE_EQ(n, 0);
  }
  MC_REQUIRE_EQ(n, 1);
}

MC_TEST(dismiss_skips) {
  int n = 0;
  {
    ScopeGuard g([&] { ++n; });
    g.dismiss();
  }
  MC_REQUIRE_EQ(n, 0);
}

MC_TEST(move_transfers_duty) {
  int n = 0;
  {
    ScopeGuard g1([&] { ++n; });
    ScopeGuard g2 = std::move(g1);
    (void)g2;
  }
  MC_REQUIRE_EQ(n, 1);
}

MC_RUN_ALL()
"""


def lab_01_02() -> str:
    return hdr(
        "01-02",
        "Owning buffer with destructor",
        "Raw `new[]` without a matching `delete[]` leaks. An owning type deletes in the destructor and disables copy (unique ownership) until move is taught in 08.",
        "`Buffer` owns `int*`; moving later; for now copy is deleted so double-free is impossible.",
    ) + r"""
#include "mc_test.hpp"

#include <algorithm>
#include <cstddef>
#include <utility>

class Buffer {
 public:
  explicit Buffer(std::size_t n) : data_(new int[n]()), size_(n) {}

  ~Buffer() { delete[] data_; }

  Buffer(const Buffer&) = delete;
  Buffer& operator=(const Buffer&) = delete;

  // Minimal move so we can return Buffer from factories.
  Buffer(Buffer&& o) noexcept : data_(o.data_), size_(o.size_) {
    o.data_ = nullptr;
    o.size_ = 0;
  }

  Buffer& operator=(Buffer&& o) noexcept {
    if (this == &o) {
      return *this;
    }
    delete[] data_;
    data_ = o.data_;
    size_ = o.size_;
    o.data_ = nullptr;
    o.size_ = 0;
    return *this;
  }

  std::size_t size() const { return size_; }
  int& operator[](std::size_t i) { return data_[i]; }
  const int& operator[](std::size_t i) const { return data_[i]; }

  void fill(int v) { std::fill_n(data_, size_, v); }

 private:
  int* data_;
  std::size_t size_;
};

Buffer make_filled(std::size_t n, int v) {
  Buffer b(n);
  b.fill(v);
  return b;
}

MC_TEST(owns_and_sizes) {
  Buffer b(4);
  MC_REQUIRE_EQ(b.size(), 4u);
  b[0] = 7;
  MC_REQUIRE_EQ(b[0], 7);
}

MC_TEST(factory_move) {
  Buffer b = make_filled(3, 9);
  MC_REQUIRE_EQ(b.size(), 3u);
  MC_REQUIRE_EQ(b[1], 9);
}

MC_TEST(move_assign_releases_old) {
  Buffer a(2);
  a.fill(1);
  Buffer b(5);
  b.fill(2);
  a = std::move(b);
  MC_REQUIRE_EQ(a.size(), 5u);
  MC_REQUIRE_EQ(a[0], 2);
  MC_REQUIRE_EQ(b.size(), 0u);
}

MC_RUN_ALL()
"""


def lab_02_01() -> str:
    return hdr(
        "02-01",
        "Virtual dispatch vs slicing",
        "Virtual calls need a pointer/reference to the base. Passing by value *slices* the derived object — virtual dispatch is lost and state is truncated.",
        "`speak(Dog{})` by value → Animal; `speak_ref(dog)` → Dog override.",
    ) + r"""
#include "mc_test.hpp"

#include <memory>
#include <string>

struct Animal {
  virtual ~Animal() = default;
  virtual std::string speak() const { return "???"; }
};

struct Dog : Animal {
  std::string speak() const override { return "woof"; }
};

struct Cat : Animal {
  std::string speak() const override { return "meow"; }
};

std::string speak_by_value(Animal a) {
  // SLICING: `a` is a pure Animal copy — Dog bits gone.
  return a.speak();
}

std::string speak_ref(const Animal& a) { return a.speak(); }

std::string speak_ptr(const Animal* a) { return a ? a->speak() : ""; }

MC_TEST(slicing_loses_override) {
  Dog d;
  MC_REQUIRE_EQ(speak_by_value(d), std::string("???"));
}

MC_TEST(ref_keeps_override) {
  Dog d;
  Cat c;
  MC_REQUIRE_EQ(speak_ref(d), std::string("woof"));
  MC_REQUIRE_EQ(speak_ref(c), std::string("meow"));
}

MC_TEST(ptr_polymorphism) {
  std::unique_ptr<Animal> a = std::make_unique<Dog>();
  MC_REQUIRE_EQ(speak_ptr(a.get()), std::string("woof"));
}

MC_RUN_ALL()
"""


def lab_02_02() -> str:
    return hdr(
        "02-02",
        "Pure interface + override",
        "A pure abstract base (`= 0`) is a port. Implementations plug in without the consumer knowing concrete types — DIP in OOP form.",
        "`Notifier` interface; `MemoryNotifier` records messages for tests.",
    ) + r"""
#include "mc_test.hpp"

#include <memory>
#include <string>
#include <vector>

struct Notifier {
  virtual ~Notifier() = default;
  virtual void notify(const std::string& msg) = 0;
};

class MemoryNotifier : public Notifier {
 public:
  void notify(const std::string& msg) override { messages_.push_back(msg); }
  const std::vector<std::string>& messages() const { return messages_; }

 private:
  std::vector<std::string> messages_;
};

class OrderService {
 public:
  explicit OrderService(Notifier& n) : notifier_(n) {}

  void place(const std::string& id) {
    // Domain logic depends on the abstraction, not MemoryNotifier.
    notifier_.notify("placed:" + id);
  }

 private:
  Notifier& notifier_;
};

MC_TEST(interface_injection) {
  MemoryNotifier mem;
  OrderService svc(mem);
  svc.place("A1");
  svc.place("B2");
  MC_REQUIRE_EQ(mem.messages().size(), 2u);
  MC_REQUIRE_EQ(mem.messages()[0], std::string("placed:A1"));
  MC_REQUIRE_EQ(mem.messages()[1], std::string("placed:B2"));
}

MC_TEST(cannot_slice_abstract) {
  // Compiling `Notifier n;` must fail — we only hold references/pointers.
  MemoryNotifier mem;
  Notifier& port = mem;
  port.notify("x");
  MC_REQUIRE_EQ(mem.messages().back(), std::string("x"));
}

MC_RUN_ALL()
"""


def lab_03_01() -> str:
    return hdr(
        "03-01",
        "Function & class templates",
        "Templates are compiled per instantiation (monomorphization). Class templates hold typed state; function templates deduce arguments.",
        "`Stack<int>` pushes 1,2; `max_of` works for int and double.",
    ) + r"""
#include "mc_test.hpp"

#include <stdexcept>
#include <vector>

template <typename T>
class Stack {
 public:
  void push(const T& v) { data_.push_back(v); }
  T pop() {
    if (data_.empty()) {
      throw std::runtime_error("empty");
    }
    T v = data_.back();
    data_.pop_back();
    return v;
  }
  bool empty() const { return data_.empty(); }
  std::size_t size() const { return data_.size(); }

 private:
  std::vector<T> data_;
};

template <typename T>
T max_of(T a, T b) {
  return a < b ? b : a;
}

MC_TEST(stack_int) {
  Stack<int> s;
  s.push(1);
  s.push(2);
  MC_REQUIRE_EQ(s.size(), 2u);
  MC_REQUIRE_EQ(s.pop(), 2);
  MC_REQUIRE_EQ(s.pop(), 1);
  MC_REQUIRE(s.empty());
}

MC_TEST(max_deduction) {
  MC_REQUIRE_EQ(max_of(3, 7), 7);
  MC_REQUIRE(max_of(2.5, 1.0) == 2.5);
}

MC_TEST(stack_string) {
  Stack<std::string> s;
  s.push("a");
  s.push("b");
  MC_REQUIRE_EQ(s.pop(), std::string("b"));
}

MC_RUN_ALL()
"""


def lab_03_02() -> str:
    return hdr(
        "03-02",
        "Specialization / concepts",
        "Full specialization customizes behavior for a type. Concepts (C++20) constrain templates with readable errors instead of deep SFINAE.",
        "`SizeOf<T>` default vs `SizeOf<void>`; `addable` concept gates `sum`.",
    ) + r"""
#include "mc_test.hpp"

#include <concepts>
#include <cstddef>
#include <string>
#include <type_traits>

template <typename T>
struct SizeOf {
  static constexpr std::size_t value = sizeof(T);
};

template <>
struct SizeOf<void> {
  static constexpr std::size_t value = 0;
};

template <typename T>
concept Addable = requires(T a, T b) {
  { a + b } -> std::convertible_to<T>;
};

template <Addable T>
T sum(T a, T b) {
  return a + b;
}

MC_TEST(primary_sizeof) {
  MC_REQUIRE(SizeOf<int>::value == sizeof(int));
}

MC_TEST(specialized_void) {
  MC_REQUIRE_EQ(SizeOf<void>::value, 0u);
}

MC_TEST(concept_sum) {
  MC_REQUIRE_EQ(sum(2, 3), 5);
  MC_REQUIRE_EQ(sum(std::string("a"), std::string("b")), std::string("ab"));
}

MC_RUN_ALL()
"""


def lab_04_01() -> str:
    return hdr(
        "04-01",
        "Containers + algorithms",
        "Prefer algorithms over raw loops. `std::sort`, `lower_bound`, and `unordered_map` cover most production data shaping.",
        "Sort ints, count frequencies, erase-remove idiom.",
    ) + r"""
#include "mc_test.hpp"

#include <algorithm>
#include <string>
#include <unordered_map>
#include <vector>

std::vector<int> sorted_copy(std::vector<int> v) {
  std::sort(v.begin(), v.end());
  return v;
}

std::unordered_map<std::string, int> frequencies(const std::vector<std::string>& words) {
  std::unordered_map<std::string, int> m;
  for (const auto& w : words) {
    ++m[w];
  }
  return m;
}

void erase_value(std::vector<int>& v, int x) {
  // erase-remove: remove shifts keepers forward; erase shrinks.
  v.erase(std::remove(v.begin(), v.end(), x), v.end());
}

MC_TEST(sort_works) {
  auto v = sorted_copy({3, 1, 2});
  MC_REQUIRE(v == std::vector<int>({1, 2, 3}));
}

MC_TEST(freq_map) {
  auto m = frequencies({"a", "b", "a", "a"});
  MC_REQUIRE_EQ(m["a"], 3);
  MC_REQUIRE_EQ(m["b"], 1);
}

MC_TEST(erase_remove) {
  std::vector<int> v{1, 2, 2, 3, 2};
  erase_value(v, 2);
  MC_REQUIRE(v == std::vector<int>({1, 3}));
}

MC_RUN_ALL()
"""


def lab_04_02() -> str:
    return hdr(
        "04-02",
        "Minimal input iterator",
        "Iterators make ranges algorithm-ready. A minimal input iterator needs `*`, `++`, and `==` — enough for a summing loop.",
        "`Iota` yields 0..n-1; `sum_iota(4) == 6`.",
    ) + r"""
#include "mc_test.hpp"

#include <iterator>

struct IotaIter {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = const int*;
  using reference = const int&;

  int value{};

  reference operator*() const { return value; }
  IotaIter& operator++() {
    ++value;
    return *this;
  }
  IotaIter operator++(int) {
    IotaIter tmp = *this;
    ++(*this);
    return tmp;
  }
  bool operator==(const IotaIter& o) const { return value == o.value; }
  bool operator!=(const IotaIter& o) const { return !(*this == o); }
};

struct Iota {
  int n{};
  IotaIter begin() const { return IotaIter{0}; }
  IotaIter end() const { return IotaIter{n}; }
};

int sum_iota(int n) {
  int s = 0;
  for (int x : Iota{n}) {
    s += x;
  }
  return s;
}

MC_TEST(sum_zero_to_three) {
  // 0+1+2+3 = 6
  MC_REQUIRE_EQ(sum_iota(4), 6);
}

MC_TEST(empty_range) {
  MC_REQUIRE_EQ(sum_iota(0), 0);
}

MC_RUN_ALL()
"""


def lab_05_01() -> str:
    return hdr(
        "05-01",
        "unique_ptr + custom deleter",
        "`unique_ptr` is exclusive ownership. Custom deleters handle non-`delete` resources (fclose, free, pool return) without changing call sites.",
        "Count deletes via custom deleter; factory returns `unique_ptr`.",
    ) + r"""
#include "mc_test.hpp"

#include <memory>

struct Stats {
  int deletes = 0;
};

struct CountDel {
  Stats* stats{};
  void operator()(int* p) const {
    delete p;
    if (stats) {
      ++stats->deletes;
    }
  }
};

using CountedPtr = std::unique_ptr<int, CountDel>;

CountedPtr make_counted(int v, Stats& s) {
  return CountedPtr(new int(v), CountDel{&s});
}

MC_TEST(unique_releases_once) {
  Stats s;
  {
    auto p = make_counted(42, s);
    MC_REQUIRE_EQ(*p, 42);
    MC_REQUIRE_EQ(s.deletes, 0);
  }
  MC_REQUIRE_EQ(s.deletes, 1);
}

MC_TEST(move_transfers) {
  Stats s;
  auto a = make_counted(7, s);
  auto b = std::move(a);
  MC_REQUIRE(a == nullptr);
  MC_REQUIRE_EQ(*b, 7);
  b.reset();
  MC_REQUIRE_EQ(s.deletes, 1);
}

MC_RUN_ALL()
"""


def lab_05_02() -> str:
    return hdr(
        "05-02",
        "shared_ptr / weak_ptr cycles",
        "`shared_ptr` cycles leak. Break cycles with `weak_ptr` (non-owning observer). `lock()` upgrades to shared if still alive.",
        "Parent↔child: child holds `weak_ptr` to parent.",
    ) + r"""
#include "mc_test.hpp"

#include <memory>
#include <string>

struct Node : std::enable_shared_from_this<Node> {
  std::string name;
  std::shared_ptr<Node> child;
  std::weak_ptr<Node> parent;

  explicit Node(std::string n) : name(std::move(n)) {}
};

void link(const std::shared_ptr<Node>& parent, const std::shared_ptr<Node>& child) {
  parent->child = child;
  child->parent = parent;  // weak — no cycle
}

MC_TEST(no_cycle_destroys) {
  std::weak_ptr<Node> watch;
  {
    auto p = std::make_shared<Node>("p");
    auto c = std::make_shared<Node>("c");
    link(p, c);
    watch = c;
    MC_REQUIRE(c->parent.lock()->name == "p");
  }
  MC_REQUIRE(watch.expired());
}

MC_TEST(lock_while_alive) {
  auto p = std::make_shared<Node>("p");
  auto c = std::make_shared<Node>("c");
  link(p, c);
  auto upgraded = c->parent.lock();
  MC_REQUIRE(static_cast<bool>(upgraded));
  MC_REQUIRE_EQ(upgraded->name, std::string("p"));
}

MC_RUN_ALL()
"""


def lab_06_01() -> str:
    return hdr(
        "06-01",
        "Basic / strong exception safety",
        "Basic: no leaks after throw. Strong: operation succeeds or state unchanged. Use copy-and-swap / commit-at-end for strong guarantee.",
        "`safe_append` keeps vector unchanged if copy throws (simulated).",
    ) + r"""
#include "mc_test.hpp"

#include <stdexcept>
#include <string>
#include <vector>

struct Boom {
  std::string s;
  static bool throw_on_copy;
  Boom(std::string v = {}) : s(std::move(v)) {}
  Boom(const Boom& o) : s(o.s) {
    if (throw_on_copy) {
      throw std::runtime_error("copy boom");
    }
  }
  Boom& operator=(const Boom& o) {
    if (throw_on_copy) {
      throw std::runtime_error("assign boom");
    }
    s = o.s;
    return *this;
  }
};

bool Boom::throw_on_copy = false;

/// Strong guarantee: either appends or leaves `v` untouched.
void safe_append(std::vector<Boom>& v, const Boom& item) {
  auto tmp = v;       // may throw — v untouched
  tmp.push_back(item);  // may throw — v untouched
  v.swap(tmp);        // noexcept move of buffers
}

MC_TEST(append_ok) {
  Boom::throw_on_copy = false;
  std::vector<Boom> v{Boom{"a"}};
  safe_append(v, Boom{"b"});
  MC_REQUIRE_EQ(v.size(), 2u);
  MC_REQUIRE_EQ(v[1].s, std::string("b"));
}

MC_TEST(strong_on_throw) {
  Boom::throw_on_copy = false;
  std::vector<Boom> v{Boom{"keep"}};
  Boom::throw_on_copy = true;
  bool threw = false;
  try {
    safe_append(v, Boom{"nope"});
  } catch (const std::runtime_error&) {
    threw = true;
  }
  Boom::throw_on_copy = false;
  MC_REQUIRE(threw);
  MC_REQUIRE_EQ(v.size(), 1u);
  MC_REQUIRE_EQ(v[0].s, std::string("keep"));
}

MC_RUN_ALL()
"""


def lab_06_02() -> str:
    return hdr(
        "06-02",
        "Result / expected error style",
        "Exceptions are for unexpected failures. Expected/Result types make recoverable errors visible in signatures — common at API boundaries.",
        "`parse_int` returns `Result<int>`; caller matches ok vs err.",
    ) + r"""
#include "mc_test.hpp"

#include <string>
#include <variant>

template <typename T, typename E>
class Result {
 public:
  static Result ok(T v) { return Result(std::move(v)); }
  static Result err(E e) { return Result(std::move(e), true); }

  bool is_ok() const { return data_.index() == 0; }
  const T& value() const { return std::get<0>(data_); }
  const E& error() const { return std::get<1>(data_); }

 private:
  explicit Result(T v) : data_(std::move(v)) {}
  Result(E e, bool) : data_(std::move(e)) {}
  std::variant<T, E> data_;
};

Result<int, std::string> parse_int(const std::string& s) {
  if (s.empty()) {
    return Result<int, std::string>::err("empty");
  }
  try {
    std::size_t idx = 0;
    int v = std::stoi(s, &idx);
    if (idx != s.size()) {
      return Result<int, std::string>::err("trailing");
    }
    return Result<int, std::string>::ok(v);
  } catch (...) {
    return Result<int, std::string>::err("bad");
  }
}

MC_TEST(parse_ok) {
  auto r = parse_int("42");
  MC_REQUIRE(r.is_ok());
  MC_REQUIRE_EQ(r.value(), 42);
}

MC_TEST(parse_empty) {
  auto r = parse_int("");
  MC_REQUIRE(!r.is_ok());
  MC_REQUIRE_EQ(r.error(), std::string("empty"));
}

MC_TEST(parse_trailing) {
  auto r = parse_int("7x");
  MC_REQUIRE(!r.is_ok());
  MC_REQUIRE_EQ(r.error(), std::string("trailing"));
}

MC_RUN_ALL()
"""


def lab_07_01() -> str:
    return hdr(
        "07-01",
        "mutex + lock_guard",
        "`lock_guard` is RAII for mutexes — unlocks on scope exit, including exceptions. Never lock two mutexes in inconsistent order (deadlock).",
        "Concurrent increments under one mutex reach exact total.",
    ) + r"""
#include "mc_test.hpp"

#include <mutex>
#include <thread>
#include <vector>

class Counter {
 public:
  void add(int n) {
    std::lock_guard<std::mutex> lock(mu_);
    value_ += n;
  }
  int get() const {
    std::lock_guard<std::mutex> lock(mu_);
    return value_;
  }

 private:
  mutable std::mutex mu_;
  int value_ = 0;
};

MC_TEST(threaded_increments) {
  Counter c;
  constexpr int threads = 8;
  constexpr int per = 1000;
  std::vector<std::thread> ts;
  for (int i = 0; i < threads; ++i) {
    ts.emplace_back([&] {
      for (int j = 0; j < per; ++j) {
        c.add(1);
      }
    });
  }
  for (auto& t : ts) {
    t.join();
  }
  MC_REQUIRE_EQ(c.get(), threads * per);
}

MC_TEST(lock_guard_unlocks) {
  std::mutex m;
  {
    std::lock_guard<std::mutex> g(m);
  }
  MC_REQUIRE(m.try_lock());
  m.unlock();
}

MC_RUN_ALL()
"""


def lab_07_02() -> str:
    return hdr(
        "07-02",
        "condition_variable + atomics",
        "CV waits for a predicate under a mutex. Atomics give lock-free flags with explicit memory ordering — start with `seq_cst`, tighten later.",
        "Producer signals consumer; atomic done flag.",
    ) + r"""
#include "mc_test.hpp"

#include <atomic>
#include <condition_variable>
#include <mutex>
#include <thread>

MC_TEST(cv_handoff) {
  std::mutex mu;
  std::condition_variable cv;
  bool ready = false;
  int payload = 0;

  std::thread producer([&] {
    std::this_thread::sleep_for(std::chrono::milliseconds(5));
    {
      std::lock_guard<std::mutex> lock(mu);
      payload = 99;
      ready = true;
    }
    cv.notify_one();
  });

  std::unique_lock<std::mutex> lock(mu);
  cv.wait(lock, [&] { return ready; });
  MC_REQUIRE_EQ(payload, 99);
  lock.unlock();
  producer.join();
}

MC_TEST(atomic_flag) {
  std::atomic<bool> done{false};
  std::thread t([&] {
    done.store(true, std::memory_order_release);
  });
  t.join();
  MC_REQUIRE(done.load(std::memory_order_acquire));
}

MC_RUN_ALL()
"""


def lab_08_01() -> str:
    return hdr(
        "08-01",
        "Move ctor / assign / Rule of Five",
        "If you define any of destructor/copy/move, audit all five. Moved-from objects must be destructible and assignable.",
        "`Handle` owns int*; move steals pointer; copy deep-copies.",
    ) + r"""
#include "mc_test.hpp"

#include <utility>

class Handle {
 public:
  explicit Handle(int v) : p_(new int(v)) {}
  ~Handle() { delete p_; }

  Handle(const Handle& o) : p_(o.p_ ? new int(*o.p_) : nullptr) {}

  Handle& operator=(const Handle& o) {
    if (this == &o) {
      return *this;
    }
    Handle tmp(o);
    swap(tmp);
    return *this;
  }

  Handle(Handle&& o) noexcept : p_(o.p_) { o.p_ = nullptr; }

  Handle& operator=(Handle&& o) noexcept {
    if (this == &o) {
      return *this;
    }
    delete p_;
    p_ = o.p_;
    o.p_ = nullptr;
    return *this;
  }

  void swap(Handle& o) noexcept { std::swap(p_, o.p_); }

  int get() const { return p_ ? *p_ : -1; }
  bool empty() const { return p_ == nullptr; }

 private:
  int* p_;
};

MC_TEST(move_ctor_steals) {
  Handle a(5);
  Handle b = std::move(a);
  MC_REQUIRE_EQ(b.get(), 5);
  MC_REQUIRE(a.empty());
}

MC_TEST(move_assign) {
  Handle a(1);
  Handle b(2);
  a = std::move(b);
  MC_REQUIRE_EQ(a.get(), 2);
  MC_REQUIRE(b.empty());
}

MC_TEST(copy_independent) {
  Handle a(3);
  Handle b = a;
  MC_REQUIRE_EQ(a.get(), 3);
  MC_REQUIRE_EQ(b.get(), 3);
}

MC_RUN_ALL()
"""


def lab_08_02() -> str:
    return hdr(
        "08-02",
        "Perfect forwarding wrapper",
        "`std::forward` preserves value category into the callee. Wrappers that take `T&&` (forwarding ref) must forward — else you force copies or can't bind rvalues correctly.",
        "`emplace_like` constructs in place from forwarded args.",
    ) + r"""
#include "mc_test.hpp"

#include <string>
#include <utility>
#include <vector>

struct Tracker {
  static int copies;
  static int moves;
  std::string s;
  Tracker(std::string v) : s(std::move(v)) {}
  Tracker(const Tracker& o) : s(o.s) { ++copies; }
  Tracker(Tracker&& o) noexcept : s(std::move(o.s)) { ++moves; }
};

int Tracker::copies = 0;
int Tracker::moves = 0;

template <typename T, typename... Args>
T make_forwarded(Args&&... args) {
  return T(std::forward<Args>(args)...);
}

template <typename C, typename... Args>
void emplace_back_fwd(C& c, Args&&... args) {
  c.emplace_back(std::forward<Args>(args)...);
}

MC_TEST(forward_string_literal) {
  auto t = make_forwarded<Tracker>("hi");
  MC_REQUIRE_EQ(t.s, std::string("hi"));
}

MC_TEST(emplace_avoids_extra_copy) {
  Tracker::copies = 0;
  Tracker::moves = 0;
  std::vector<Tracker> v;
  v.reserve(2);
  emplace_back_fwd(v, std::string("a"));
  MC_REQUIRE_EQ(Tracker::copies, 0);
  MC_REQUIRE_EQ(v[0].s, std::string("a"));
}

MC_RUN_ALL()
"""


def lab_09_01() -> str:
    return hdr(
        "09-01",
        "SRP + DIP with abstract ports",
        "One reason to change per type. High-level policy depends on abstractions (ports), not concrete I/O — inject fakes in tests.",
        "`Pricing` uses `RateProvider` port; fake returns fixed rate.",
    ) + r"""
#include "mc_test.hpp"

#include <memory>
#include <string>

struct RateProvider {
  virtual ~RateProvider() = default;
  virtual double rate_for(const std::string& sku) const = 0;
};

struct FixedRates : RateProvider {
  double rate_for(const std::string&) const override { return 1.25; }
};

class Pricing {
 public:
  explicit Pricing(const RateProvider& rates) : rates_(rates) {}
  double total(const std::string& sku, int qty) const {
    return rates_.rate_for(sku) * qty;
  }

 private:
  const RateProvider& rates_;
};

MC_TEST(dip_with_fake) {
  FixedRates rates;
  Pricing pricing(rates);
  MC_REQUIRE(pricing.total("x", 4) == 5.0);
}

MC_RUN_ALL()
"""


def lab_09_02() -> str:
    return hdr(
        "09-02",
        "OCP strategy + ISP",
        "OCP: add behavior via new types, not edits to a switch god. ISP: clients depend on narrow interfaces, not fat ones.",
        "`Discount` strategies; `Reader` vs `Writer` segregated.",
    ) + r"""
#include "mc_test.hpp"

#include <memory>
#include <string>
#include <vector>

struct Discount {
  virtual ~Discount() = default;
  virtual double apply(double price) const = 0;
};

struct PercentOff : Discount {
  double pct;
  explicit PercentOff(double p) : pct(p) {}
  double apply(double price) const override { return price * (1.0 - pct); }
};

struct FlatOff : Discount {
  double amount;
  explicit FlatOff(double a) : amount(a) {}
  double apply(double price) const override {
    return price > amount ? price - amount : 0.0;
  }
};

double checkout(double price, const std::vector<const Discount*>& rules) {
  double p = price;
  for (auto* r : rules) {
    p = r->apply(p);
  }
  return p;
}

struct Reader {
  virtual ~Reader() = default;
  virtual std::string read() const = 0;
};

struct Writer {
  virtual ~Writer() = default;
  virtual void write(const std::string&) = 0;
};

struct MemStore : Reader, Writer {
  mutable std::string data;
  std::string read() const override { return data; }
  void write(const std::string& s) override { data = s; }
};

MC_TEST(ocp_strategies) {
  PercentOff p(0.10);
  FlatOff f(5.0);
  std::vector<const Discount*> rules{&p, &f};
  // 100 * 0.9 = 90; 90 - 5 = 85
  MC_REQUIRE(checkout(100.0, rules) == 85.0);
}

MC_TEST(isp_segregation) {
  MemStore store;
  Writer& w = store;
  Reader& r = store;
  w.write("ok");
  MC_REQUIRE_EQ(r.read(), std::string("ok"));
}

MC_RUN_ALL()
"""


def lab_10_01() -> str:
    return hdr(
        "10-01",
        "Fluent builder",
        "Builders assemble complex values with defaults and validation at `build()`. Prefer for many optional fields over telescoping ctors.",
        "`HttpRequest::Builder` sets method/url; build fails without url.",
    ) + r"""
#include "mc_test.hpp"

#include <optional>
#include <stdexcept>
#include <string>

struct HttpRequest {
  std::string method;
  std::string url;
  int timeout_ms;

  class Builder {
   public:
    Builder& method(std::string m) {
      method_ = std::move(m);
      return *this;
    }
    Builder& url(std::string u) {
      url_ = std::move(u);
      return *this;
    }
    Builder& timeout_ms(int t) {
      timeout_ = t;
      return *this;
    }
    HttpRequest build() const {
      if (!url_) {
        throw std::runtime_error("url required");
      }
      return HttpRequest{method_.value_or("GET"), *url_, timeout_.value_or(5000)};
    }

   private:
    std::optional<std::string> method_;
    std::optional<std::string> url_;
    std::optional<int> timeout_;
  };
};

MC_TEST(builder_defaults) {
  auto req = HttpRequest::Builder().url("https://x").build();
  MC_REQUIRE_EQ(req.method, std::string("GET"));
  MC_REQUIRE_EQ(req.timeout_ms, 5000);
}

MC_TEST(builder_custom) {
  auto req = HttpRequest::Builder().method("POST").url("/v1").timeout_ms(100).build();
  MC_REQUIRE_EQ(req.method, std::string("POST"));
  MC_REQUIRE_EQ(req.url, std::string("/v1"));
  MC_REQUIRE_EQ(req.timeout_ms, 100);
}

MC_TEST(builder_requires_url) {
  bool threw = false;
  try {
    (void)HttpRequest::Builder().method("GET").build();
  } catch (const std::runtime_error&) {
    threw = true;
  }
  MC_REQUIRE(threw);
}

MC_RUN_ALL()
"""


def lab_10_02() -> str:
    return hdr(
        "10-02",
        "Type erasure / any-callable",
        "Type erasure stores heterogeneous callables behind one type (`std::function` pattern). Useful for callbacks without templating the whole API.",
        "`Action` wraps lambdas; invoke stores side effects.",
    ) + r"""
#include "mc_test.hpp"

#include <functional>
#include <memory>
#include <string>
#include <utility>

class Action {
 public:
  Action() = default;

  template <typename F>
  Action(F f) : inv_(std::make_unique<Model<F>>(std::move(f))) {}

  void operator()() const {
    if (inv_) {
      inv_->call();
    }
  }
  explicit operator bool() const { return static_cast<bool>(inv_); }

 private:
  struct Concept {
    virtual ~Concept() = default;
    virtual void call() = 0;
  };
  template <typename F>
  struct Model : Concept {
    F f;
    explicit Model(F fn) : f(std::move(fn)) {}
    void call() override { f(); }
  };
  std::unique_ptr<Concept> inv_;
};

MC_TEST(erased_lambda) {
  int n = 0;
  Action a([&] { n += 2; });
  a();
  a();
  MC_REQUIRE_EQ(n, 4);
}

MC_TEST(empty_action) {
  Action a;
  MC_REQUIRE(!a);
  a();  // no-op
}

MC_RUN_ALL()
"""


def lab_11_01() -> str:
    return hdr(
        "11-01",
        "Ranges / algorithm pipeline",
        "C++20 ranges compose lazily. Even without ranges, algorithm pipelines (`transform`+`copy_if`) keep intent clear and allocation explicit.",
        "Filter evens, square them — via ranges if available.",
    ) + r"""
#include "mc_test.hpp"

#include <algorithm>
#include <ranges>
#include <vector>

std::vector<int> even_squares(const std::vector<int>& in) {
  std::vector<int> out;
  for (int x : in | std::views::filter([](int v) { return v % 2 == 0; })
                  | std::views::transform([](int v) { return v * v; })) {
    out.push_back(x);
  }
  return out;
}

MC_TEST(pipeline) {
  auto v = even_squares({1, 2, 3, 4, 5});
  MC_REQUIRE(v == std::vector<int>({4, 16}));
}

MC_TEST(empty_in) {
  MC_REQUIRE(even_squares({}).empty());
}

MC_RUN_ALL()
"""


def lab_11_02() -> str:
    return hdr(
        "11-02",
        "Pure transform + impure edge",
        "Keep domain transforms pure (no I/O). Impure edges load/store. Tests hit the pure core without mocks for disks.",
        "`normalize` pure; `load_and_normalize` is the impure edge stub.",
    ) + r"""
#include "mc_test.hpp"

#include <cctype>
#include <string>
#include <vector>

/// Pure: deterministic, no I/O.
std::string normalize(std::string s) {
  std::string out;
  out.reserve(s.size());
  for (unsigned char c : s) {
    if (std::isalnum(c)) {
      out.push_back(static_cast<char>(std::tolower(c)));
    }
  }
  return out;
}

std::vector<std::string> normalize_all(std::vector<std::string> rows) {
  for (auto& r : rows) {
    r = normalize(std::move(r));
  }
  return rows;
}

/// Impure edge (stub): would read file / network in production.
std::vector<std::string> load_and_normalize(const std::vector<std::string>& raw) {
  return normalize_all(raw);
}

MC_TEST(pure_normalize) {
  MC_REQUIRE_EQ(normalize("Ab-C!"), std::string("abc"));
}

MC_TEST(batch_edge) {
  auto out = load_and_normalize({"Hi!", "X Y"});
  MC_REQUIRE(out == std::vector<std::string>({"hi", "xy"}));
}

MC_RUN_ALL()
"""


def lab_12_01() -> str:
    return hdr(
        "12-01",
        "TDD fizzbuzz",
        "Red-green-refactor: write the failing assertion first (mentally), implement the minimum, then tidy. Tests are the spec.",
        "1→1, 3→Fizz, 5→Buzz, 15→FizzBuzz.",
    ) + r"""
#include "mc_test.hpp"

#include <string>

std::string fizzbuzz(int n) {
  if (n % 15 == 0) {
    return "FizzBuzz";
  }
  if (n % 3 == 0) {
    return "Fizz";
  }
  if (n % 5 == 0) {
    return "Buzz";
  }
  return std::to_string(n);
}

MC_TEST(plain_number) { MC_REQUIRE_EQ(fizzbuzz(1), std::string("1")); }
MC_TEST(fizz) { MC_REQUIRE_EQ(fizzbuzz(3), std::string("Fizz")); }
MC_TEST(buzz) { MC_REQUIRE_EQ(fizzbuzz(10), std::string("Buzz")); }
MC_TEST(fizzbuzz_case) { MC_REQUIRE_EQ(fizzbuzz(30), std::string("FizzBuzz")); }

MC_RUN_ALL()
"""


def lab_12_02() -> str:
    return hdr(
        "12-02",
        "Refactor legacy under tests",
        "Characterization tests lock behavior before you touch structure. Refactor for clarity only while green.",
        "Legacy `total_price` → extracted tax helper; same results.",
    ) + r"""
#include "mc_test.hpp"

#include <cmath>

// --- "legacy" style (still correct) kept as reference contract ---
double legacy_total(double price, double tax_rate, int qty) {
  return (price * qty) * (1.0 + tax_rate);
}

// --- refactored ---
double tax_amount(double subtotal, double tax_rate) { return subtotal * tax_rate; }

double total_price(double price, double tax_rate, int qty) {
  const double sub = price * qty;
  return sub + tax_amount(sub, tax_rate);
}

MC_TEST(characterization) {
  MC_REQUIRE(std::abs(legacy_total(10, 0.1, 2) - 22.0) < 1e-9);
}

MC_TEST(refactor_matches) {
  MC_REQUIRE(std::abs(total_price(10, 0.1, 2) - legacy_total(10, 0.1, 2)) < 1e-9);
  MC_REQUIRE(std::abs(total_price(5, 0.0, 3) - 15.0) < 1e-9);
}

MC_RUN_ALL()
"""


def lab_13_01() -> str:
    return hdr(
        "13-01",
        "Batch settle / partial failure",
        "Batch jobs must settle per item: one failure must not silently mark the whole batch OK — or wrongly abort without recording successes.",
        "`settle` returns ok/fail counts and per-item outcomes.",
    ) + r"""
#include "mc_test.hpp"

#include <string>
#include <variant>
#include <vector>

struct Ok {
  std::string id;
};
struct Err {
  std::string id;
  std::string reason;
};
using Outcome = std::variant<Ok, Err>;

struct SettleReport {
  int ok = 0;
  int fail = 0;
  std::vector<Outcome> items;
};

using ItemFn = Outcome (*)(const std::string&);

SettleReport settle(const std::vector<std::string>& ids, ItemFn fn) {
  SettleReport r;
  for (const auto& id : ids) {
    Outcome o = fn(id);
    if (std::holds_alternative<Ok>(o)) {
      ++r.ok;
    } else {
      ++r.fail;
    }
    r.items.push_back(std::move(o));
  }
  return r;
}

Outcome process(const std::string& id) {
  if (id.empty()) {
    return Err{"", "empty"};
  }
  if (id[0] == '!') {
    return Err{id, "rejected"};
  }
  return Ok{id};
}

MC_TEST(partial_counts) {
  auto r = settle({"a", "!b", "c"}, process);
  MC_REQUIRE_EQ(r.ok, 2);
  MC_REQUIRE_EQ(r.fail, 1);
  MC_REQUIRE_EQ(r.items.size(), 3u);
}

MC_TEST(all_ok) {
  auto r = settle({"x", "y"}, process);
  MC_REQUIRE_EQ(r.fail, 0);
}

MC_RUN_ALL()
"""


def lab_13_02() -> str:
    return hdr(
        "13-02",
        "Retry + budget",
        "Flaky deps need bounded retries. Cap attempts and total budget — unbounded retry is a production incident.",
        "`retry` succeeds on 3rd try within budget; fails when budget exhausted.",
    ) + r"""
#include "mc_test.hpp"

#include <functional>

struct RetryBudget {
  int max_attempts;
  int attempts_used = 0;
  bool allow() {
    if (attempts_used >= max_attempts) {
      return false;
    }
    ++attempts_used;
    return true;
  }
};

template <typename F>
bool retry(RetryBudget& budget, F&& fn) {
  while (budget.allow()) {
    if (fn()) {
      return true;
    }
  }
  return false;
}

MC_TEST(succeeds_within_budget) {
  RetryBudget b{5};
  int n = 0;
  bool ok = retry(b, [&] {
    ++n;
    return n >= 3;
  });
  MC_REQUIRE(ok);
  MC_REQUIRE_EQ(n, 3);
  MC_REQUIRE_EQ(b.attempts_used, 3);
}

MC_TEST(fails_when_exhausted) {
  RetryBudget b{2};
  int n = 0;
  bool ok = retry(b, [&] {
    ++n;
    return false;
  });
  MC_REQUIRE(!ok);
  MC_REQUIRE_EQ(b.attempts_used, 2);
}

MC_RUN_ALL()
"""


def lab_14_01() -> str:
    return hdr(
        "14-01",
        "Feature detection helpers",
        "Toolchain labs: encode compile-time feature checks your CMake/options would gate. Know what `__cplusplus` and feature-test macros mean.",
        "Detect C++20 and `std::span` availability-style helpers.",
    ) + r"""
#include "mc_test.hpp"

#include <string>

constexpr bool is_cpp20_or_later() {
#if defined(__cplusplus) && __cplusplus >= 202002L
  return true;
#else
  return false;
#endif
}

constexpr bool has_span_header() {
#if defined(__cpp_lib_span) && __cpp_lib_span >= 201902L
  return true;
#elif __has_include(<span>)
  return true;
#else
  return false;
#endif
}

std::string standard_label() {
  if (is_cpp20_or_later()) {
    return "c++20+";
  }
  return "pre-c++20";
}

MC_TEST(curriculum_targets_cpp20) {
  // This track builds with -std=c++20.
  MC_REQUIRE(is_cpp20_or_later());
  MC_REQUIRE_EQ(standard_label(), std::string("c++20+"));
}

MC_TEST(span_detectable) {
  MC_REQUIRE(has_span_header());
}

MC_RUN_ALL()
"""


def lab_14_02() -> str:
    return hdr(
        "14-02",
        "Warning / assert hygiene",
        "Treat warnings as errors in CI. Use `static_assert` for invariants; prefer explicit casts over silencing. `[[nodiscard]]` catches ignored results.",
        "nodiscard parse; static_assert size; narrowing checked.",
    ) + r"""
#include "mc_test.hpp"

#include <cstdint>
#include <limits>
#include <optional>
#include <string>

[[nodiscard]] std::optional<int> parse_nonneg(const std::string& s) {
  if (s.empty() || s[0] == '-') {
    return std::nullopt;
  }
  try {
    return std::stoi(s);
  } catch (...) {
    return std::nullopt;
  }
}

bool fits_in_int16(int v) {
  return v >= std::numeric_limits<std::int16_t>::min() &&
         v <= std::numeric_limits<std::int16_t>::max();
}

static_assert(sizeof(std::int32_t) == 4, "int32 must be 4 bytes");

MC_TEST(nodiscard_parse) {
  auto a = parse_nonneg("12");
  MC_REQUIRE(a.has_value());
  MC_REQUIRE_EQ(*a, 12);
  MC_REQUIRE(!parse_nonneg("-1").has_value());
}

MC_TEST(narrow_check) {
  MC_REQUIRE(fits_in_int16(1000));
  MC_REQUIRE(!fits_in_int16(100000));
}

MC_RUN_ALL()
"""


def lab_15_01() -> str:
    return hdr(
        "15-01",
        "Parse untrusted input safely",
        "Never trust length prefixes from the wire. Cap sizes, reject oversized claims, and avoid unbounded allocation.",
        "`parse_frame` rejects length > cap; accepts small payloads.",
    ) + r"""
#include "mc_test.hpp"

#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

struct Frame {
  std::string payload;
};

struct ParseErr {
  std::string why;
};

std::variant<Frame, ParseErr> parse_frame(std::string_view bytes, std::size_t max_payload) {
  // layout: 1 byte length + payload
  if (bytes.size() < 1) {
    return ParseErr{"short"};
  }
  const auto claimed = static_cast<std::size_t>(static_cast<unsigned char>(bytes[0]));
  if (claimed > max_payload) {
    return ParseErr{"too_large"};
  }
  if (bytes.size() < 1 + claimed) {
    return ParseErr{"truncated"};
  }
  return Frame{std::string(bytes.substr(1, claimed))};
}

MC_TEST(accepts_small) {
  std::string raw;
  raw.push_back(3);
  raw += "abc";
  auto r = parse_frame(raw, 16);
  MC_REQUIRE(std::holds_alternative<Frame>(r));
  MC_REQUIRE_EQ(std::get<Frame>(r).payload, std::string("abc"));
}

MC_TEST(rejects_over_cap) {
  std::string raw;
  raw.push_back(200);
  raw += std::string(200, 'x');
  auto r = parse_frame(raw, 32);
  MC_REQUIRE(std::holds_alternative<ParseErr>(r));
  MC_REQUIRE_EQ(std::get<ParseErr>(r).why, std::string("too_large"));
}

MC_TEST(rejects_truncated) {
  std::string raw;
  raw.push_back(5);
  raw += "ab";
  auto r = parse_frame(raw, 32);
  MC_REQUIRE(std::holds_alternative<ParseErr>(r));
}

MC_RUN_ALL()
"""


def lab_15_02() -> str:
    return hdr(
        "15-02",
        "Overflow checks + secret scrub",
        "Checked arithmetic beats silent wrap. Secrets must not linger in logs or reusable buffers — scrub when done.",
        "`checked_add` fails on overflow; `Secret` zeroes memory on destroy.",
    ) + r"""
#include "mc_test.hpp"

#include <cstdint>
#include <limits>
#include <optional>
#include <string>
#include <vector>

std::optional<std::uint32_t> checked_add(std::uint32_t a, std::uint32_t b) {
  if (a > std::numeric_limits<std::uint32_t>::max() - b) {
    return std::nullopt;
  }
  return a + b;
}

class Secret {
 public:
  explicit Secret(std::string v) : data_(std::move(v)) {}
  ~Secret() { scrub(); }

  Secret(const Secret&) = delete;
  Secret& operator=(const Secret&) = delete;

  Secret(Secret&& o) noexcept : data_(std::move(o.data_)) { o.data_.clear(); }
  Secret& operator=(Secret&& o) noexcept {
    if (this != &o) {
      scrub();
      data_ = std::move(o.data_);
      o.data_.clear();
    }
    return *this;
  }

  const std::string& view() const { return data_; }

  void scrub() {
    for (char& c : data_) {
      c = '\0';
    }
    data_.clear();
  }

 private:
  std::string data_;
};

MC_TEST(add_ok) {
  auto v = checked_add(2, 3);
  MC_REQUIRE(v.has_value());
  MC_REQUIRE_EQ(*v, 5u);
}

MC_TEST(add_overflow) {
  auto v = checked_add(std::numeric_limits<std::uint32_t>::max(), 1);
  MC_REQUIRE(!v.has_value());
}

MC_TEST(secret_scrub) {
  Secret s("password");
  MC_REQUIRE_EQ(s.view(), std::string("password"));
  s.scrub();
  MC_REQUIRE(s.view().empty());
}

MC_RUN_ALL()
"""


def lab_16_01() -> str:
    return hdr(
        "16-01",
        "Minimal public surface",
        "Libraries: only export what users need. Hide helpers in detail namespaces / anonymous namespaces / private headers.",
        "`mc::version()` public; `detail::join` not part of stable API (demonstrated).",
    ) + r"""
#include "mc_test.hpp"

#include <string>
#include <vector>

namespace mc {
namespace detail {
// NOT part of public API — may change without semver major.
inline std::string join(const std::vector<std::string>& parts, char sep) {
  std::string out;
  for (std::size_t i = 0; i < parts.size(); ++i) {
    if (i) {
      out.push_back(sep);
    }
    out += parts[i];
  }
  return out;
}
}  // namespace detail

/// Public: stable.
inline std::string version() { return "1.0.0"; }

/// Public: thin wrapper — implementation may use detail::join.
inline std::string csv(const std::vector<std::string>& parts) {
  return detail::join(parts, ',');
}

}  // namespace mc

MC_TEST(public_version) {
  MC_REQUIRE_EQ(mc::version(), std::string("1.0.0"));
}

MC_TEST(csv_via_hidden_join) {
  MC_REQUIRE_EQ(mc::csv({"a", "b", "c"}), std::string("a,b,c"));
}

MC_RUN_ALL()
"""


def lab_16_02() -> str:
    return hdr(
        "16-02",
        "Semver / ABI notes in code",
        "Semver: breaking API → major; additive → minor; fixes → patch. ABI breaks are subtler (layout, calling convention) — document and version shared libs.",
        "`ApiVersion` encodes major.minor; `is_compatible` checks major match.",
    ) + r"""
#include "mc_test.hpp"

struct ApiVersion {
  int major;
  int minor;
  int patch;

  /// Same major, caller minor <= provider minor.
  bool is_compatible_with(ApiVersion provider) const {
    if (major != provider.major) {
      return false;
    }
    if (minor > provider.minor) {
      return false;
    }
    return true;
  }
};

enum class Bump { Major, Minor, Patch };

ApiVersion bump(ApiVersion v, Bump b) {
  switch (b) {
    case Bump::Major:
      return {v.major + 1, 0, 0};
    case Bump::Minor:
      return {v.major, v.minor + 1, 0};
    case Bump::Patch:
      return {v.major, v.minor, v.patch + 1};
  }
  return v;
}

MC_TEST(compatible_same_major) {
  ApiVersion client{1, 2, 0};
  ApiVersion lib{1, 4, 3};
  MC_REQUIRE(client.is_compatible_with(lib));
}

MC_TEST(incompatible_major) {
  ApiVersion client{2, 0, 0};
  ApiVersion lib{1, 9, 0};
  MC_REQUIRE(!client.is_compatible_with(lib));
}

MC_TEST(bump_rules) {
  ApiVersion v{1, 2, 3};
  auto major = bump(v, Bump::Major);
  MC_REQUIRE_EQ(major.major, 2);
  MC_REQUIRE_EQ(major.minor, 0);
  auto minor = bump(v, Bump::Minor);
  MC_REQUIRE_EQ(minor.minor, 3);
  MC_REQUIRE_EQ(minor.patch, 0);
}

MC_RUN_ALL()
"""


LAB_IMPL = {
    "00-01": lab_00_01,
    "00-02": lab_00_02,
    "01-01": lab_01_01,
    "01-02": lab_01_02,
    "02-01": lab_02_01,
    "02-02": lab_02_02,
    "03-01": lab_03_01,
    "03-02": lab_03_02,
    "04-01": lab_04_01,
    "04-02": lab_04_02,
    "05-01": lab_05_01,
    "05-02": lab_05_02,
    "06-01": lab_06_01,
    "06-02": lab_06_02,
    "07-01": lab_07_01,
    "07-02": lab_07_02,
    "08-01": lab_08_01,
    "08-02": lab_08_02,
    "09-01": lab_09_01,
    "09-02": lab_09_02,
    "10-01": lab_10_01,
    "10-02": lab_10_02,
    "11-01": lab_11_01,
    "11-02": lab_11_02,
    "12-01": lab_12_01,
    "12-02": lab_12_02,
    "13-01": lab_13_01,
    "13-02": lab_13_02,
    "14-01": lab_14_01,
    "14-02": lab_14_02,
    "15-01": lab_15_01,
    "15-02": lab_15_02,
    "16-01": lab_16_01,
    "16-02": lab_16_02,
}


def write(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    print("wrote", path.relative_to(ROOT))


def main() -> None:
    lab_entries: list[tuple[str, str, str]] = []  # id, mod, filename stem

    for mod_dir, title, outcome in MODULES:
        labs = LABS[mod_dir]
        mod_path = ROOT / mod_dir
        write(mod_path / "LESSON.md", lesson_md(mod_dir, title, outcome, labs))

        cmake_labs = []
        for lid, slug, ltitle in labs:
            fname = f"lab_{lid.replace('-', '_')}_{slug}.cpp"
            src = LAB_IMPL[lid]()
            # Fix missing includes spotted in generators
            if "std::string" in src and "#include <string>" not in src:
                src = src.replace('#include "mc_test.hpp"\n', '#include "mc_test.hpp"\n\n#include <string>\n', 1)
            if "std::variant" in src and "#include <variant>" not in src:
                src = src.replace('#include "mc_test.hpp"\n', '#include "mc_test.hpp"\n\n#include <variant>\n', 1)
            if "std::chrono" in src and "#include <chrono>" not in src:
                src = src.replace('#include "mc_test.hpp"\n', '#include "mc_test.hpp"\n\n#include <chrono>\n', 1)
            write(mod_path / fname, src)
            cmake_labs.append((lid, fname))
            lab_entries.append((lid, mod_dir, fname))

        # per-module CMakeLists
        lines = [
            f"# {mod_dir}",
            f"set(MC_MODULE_DIR ${{CMAKE_CURRENT_SOURCE_DIR}})",
        ]
        for lid, fname in cmake_labs:
            tgt = f"lab_{lid.replace('-', '_')}"
            lines += [
                f"add_executable({tgt} {fname})",
                f"target_include_directories({tgt} PRIVATE ${{MC_INCLUDE}})",
                f"target_compile_features({tgt} PRIVATE cxx_std_20)",
                f"add_test(NAME {lid} COMMAND {tgt})",
            ]
        write(mod_path / "CMakeLists.txt", "\n".join(lines) + "\n")

    # Manifest for Makefile / run-lab
    manifest = "\n".join(f"{lid} {mod} {fname}" for lid, mod, fname in lab_entries) + "\n"
    write(ROOT / "labs.manifest", manifest)
    print(f"generated {len(lab_entries)} labs")


if __name__ == "__main__":
    main()
