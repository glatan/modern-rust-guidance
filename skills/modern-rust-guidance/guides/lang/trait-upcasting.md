---
id: trait-upcasting
title: "Trait upcasting: dyn SubTrait -> dyn SuperTrait"
since: "1.86"
edition: any
keywords: [trait upcasting, upcasting trait objects, upcasting, dyn Trait, supertrait, coercion, trait object]
supersedes: ["as_super(&self) -> &dyn Super methods", "enum wrappers"]
legacy-patterns: ["fn as_display", "&dyn Any + downcast", "trait Super: Sub"]
category: lang
status: curated
---

# Trait upcasting

## When this applies

`&dyn Sub` / `Box<dyn Sub>` / `Arc<dyn Sub>` where `Sub: Super` — coercion to `&dyn Super` just works now. Previously you needed `fn as_super(&self) -> &dyn Super` in every trait.

## Modern pattern

```rust
use std::fmt::Display;

trait Widget: Display {
    fn render(&self);
}

struct Label(String);
impl Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl Widget for Label {
    fn render(&self) {}
}

fn show(w: &dyn Widget) {
    let d: &dyn Display = w; // plain coercion — no helper method
    println!("{d}");
}
```

Works through `Box`, `Rc`, `Arc`, `&`, `&mut` — anywhere the unsize coercion applies.

## Legacy pattern to avoid

```rust,ignore
trait Widget: Display {
    fn render(&self);
    fn as_display(&self) -> &dyn Display; // boilerplate, dies with 1.86
}
```

## Fallback for older Rust (< 1.86)

Keep `as_*` helper methods, or the `trait_upcasting` unstable feature on nightly.

## Gotchas

- **Ambiguity**: `dyn Sub` → `dyn Super` requires `Super` to be a *direct or transitive* supertrait — multiple paths are fine, unrelated traits need the actual type.
- `dyn Any` downcasting stays unchanged; upcasting doesn't replace it (upcast = forget info, downcast = recover it).
- Vtable: the coercion keeps the object's data pointer + swaps vtable — zero cost.
- Doesn't apply to `dyn Trait<Assoc = T>` → `dyn Super` when `Super` doesn't know the projection — the target type must be derivable.
- Trait objects with `Self: Sized` methods upcast fine — those methods were never callable via `dyn` anyway.
