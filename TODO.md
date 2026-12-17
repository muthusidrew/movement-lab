# Movement Lab — TODO

## ✅ Done

### Framework / infrastructure

- [x] Ported renderer from GPUI to macroquad (immediate mode, no clone/copy ceremony)
- [x] Removed `render.rs` deferred-closure clones — world drawn by borrowing `&GameEngine`
- [x] Fixed input: `is_key_down` for held state, `is_key_pressed`/`is_key_released` for one-shots
- [x] Fixed Shift dash (was using `on_key_down` in GPUI; `is_key_pressed` in macroquad)
- [x] Trail alpha fixed (`Color::new` with explicit f32 components, not `from_hex`)
- [x] Fixed timestep accumulator (`TICK = 1/60`, `while acc >= TICK { step(TICK) }`)
- [x] Camera viewport clips arena to sidebar-free region (`Camera2D.viewport`)
- [x] Camera scales world → viewport via `from_display_rect(0,0,ARENA_W,ARENA_H)`
- [x] Y-axis flip on camera so world (0,0) is top-left
- [x] All CONSTS declared appropriately, no magic variables
- [x] Confirm window resize behavior — camera rebuilt each frame, works

### Level / engine structure

- [x] `Level` struct extracted: platforms, orbs, player_spawn, width, height
- [x] `GameEngine::new(level)` takes a layout; engine no longer hardcodes geometry
- [x] `LevelId` enum + `next()`/`build()`/`name()`, `GameEngine::next_level()` + `load_level()`
- [x] Level switching preserves `params` (the "don't reset tuning" fix)
- [x] `Player::new(spawn_x, spawn_y)` constructor; `respawn()` collapses to one line
- [x] `PLAYER_W` / `PLAYER_H` promoted to `pub const`s

### Rendering

- [x] **Render interpolation** — `prev_x`/`prev_y` snapshot at top of `step()`,
      lerp by `acc / TICK` for render. Streak guard: reset `prev` when `dx`/`dy` > 100.
- [x] **Letterboxing** — `fit_viewport()` preserves world aspect, no stretching.

### Movement models

- [x] `MovementModel` enum: `TargetVelocity` + `ForceDrag`
- [x] `MovementParams` gained `model`, `move_force`, `drag`, `fall_gravity_mult`
- [x] **Asymmetric gravity** — `fall_gravity_mult` applies to both models.
      `1.0` = symmetric (HK/Ghostrunner unchanged), `2.0` = N+ fall speed.
- [x] **Additive jump for ForceDrag** — `vy += -jump_force * gravity_dir`
      (vs. reset for TargetVelocity). This is what makes N+ wall-chains stack.
- [x] N+ preset (`MovementParams::n_plus()`) tuned for the 820×500 arena.
- [x] Fixed logic bug preventing jumping in realistic momentum (`grounded ||` gate).

- [x] **Wall friction** — currently wall contact only zeros `vx`, so sliding down
      a wall accelerates freely under gravity. N+ applies `WALL_FRICTION = 6`
      to vertical velocity while wall-sliding (`vy -= WALL_FRICTION * vy * dt`).
      Add `wall_friction: f32` to `MovementParams`, apply in the Y-collision
      loop when X-collision indicated a wall contact. This is the missing piece
      between "stopped by a wall" and "sliding down a wall."
- [x] **Separate `drag_y` from `drag`** — currently vertical drag = `drag * 0.5`
      (hardcoded N+ ratio). Expose as `drag_y: f32` so you can tune fall
      terminal velocity independently. Terminal fall = `fall_gravity_mult * gravity / drag_y`. Decided its better to have `drag_surface` and `drag_air`.
- [x] **Terminal velocity readout** — with ForceDrag, `move_force / drag` is the
      horizontal terminal and `fall_gravity_mult * gravity / (drag * 0.5)` is the
      fall terminal. Show both live in the sidebar next to the sliders. Cheap,
      and it turns the sliders into an actual tuning interface.

### UI

- [x] Sidebar UI via `widgets::Group` + vertical layout
- [x] Preset buttons: Hollow Knight / Realistic / Ghostrunner / N+
- [x] Gravity flip + freeze buttons
- [x] **Live-tuning HUD** — sliders for all model-relevant params, gated by
      `MovementModel`. Includes `fall_gravity_mult` and `coyote_time`.
- [x] Custom widget skin (WHITE text, font_size 18)

---

## 🔧 Correctness / immediate

Nothing pending.

---

## 🎮 Feel mechanics

**Primary target is now the N+ / ForceDrag family.** The HK/Ghostrunner items
below are still valid feel experiments, but the movement model you actually
like is ForceDrag — prioritize it.

### ForceDrag family (N+)

- [ ] **Slope launch** — `pow(abs(dot), 1/4)` velocity redirection on slope contact.
      Requires slope collision (angled surfaces) — a bigger feature than flat
      platform collision. Defer until after wall mechanics.

### Hollow Knight family

- [ ] **Apex hang** — `apex_gravity_mult` applied when `|vy|` is small (< ~100).
      Gives the floaty apex moment.
- [ ] **Separate `ground_decel` from `ground_accel`.** HK stops much faster than it
      accelerates. Currently the same constant drives both.
- [ ] **HK-style dash model** — discrete: fixed distance, resets to `move_speed`
      after, refreshes on ground contact. Follows the `MovementModel` pattern —
      a `DashModel` enum (`MomentumPreserving` vs `Discrete`) on `MovementParams`.
- [ ] **Pogo / down-attack bounce** (HK signature) — optional but fun.

### Ghostrunner family

- [ ] **Momentum-preserving dash** — already roughly happens via accel-decay after
      `dash_timer`; make it deliberate and tune. Exiting a dash keeps most speed.
- [ ] **Slide** — crouch-while-moving, own friction curve, low profile.
- [ ] **Event-triggered time dilation** — briefly slow `world_time_scale` on
      dash / dodge / kill (currently slow-mo is a held key only).
- [ ] **Wall run** — vertical wall contact + sustained input = slide along wall.
      Depends on wall detection from the wall-jump work below.

### Cross-model

- [ ] **Expose `jump_buffer` duration** — currently a hardcoded `JUMP_BUFFER_DURATION`
      const. Add to `MovementParams` and expose a slider. Coyote is already exposed.
- [ ] **Preset-switch momentum policy** — when you swap models mid-play, velocity
      currently carries over unchanged. Decide: preserve (interesting, tests
      model differences in a live trajectory) or reset (cleaner, avoids
      weird momentum spikes from switching). Probably keep as-is but document.

---

## 🧱 Bigger features

### Wall jumping

- [ ] Capture `wall_dir: f32` (−1 left, +1 right, 0 none) in the X-collision loop
      (currently only `vx = 0`, info discarded). **This is also a prerequisite
      for wall friction.**
- [ ] `wall_dir` decays on a timer (like `coyote_timer`).
- [ ] `wall_lockout: f32` (~0.1–0.2s) on wall-jump launch — **essential**, otherwise
      you re-stick to the same wall and climb infinitely. The #1 forgotten detail.
- [ ] Wall jump launch = away from wall (`-wall_dir` for vx) + upward impulse.
- [ ] For ForceDrag model, wall jump should use **additive** impulse (same as jump),
      so chaining wall jumps stacks velocity. This is the N+ feel.
- [ ] Refresh dash / coyote on wall contact as appropriate per model.

### Portals

- [ ] `Portal { pos: Vec2, normal: Vec2 }` in `Level`, store as pairs.
- [ ] Detection: player AABB intersects portal rect/plane.
- [ ] Teleport: set player center to exit portal center (+ offset along exit normal).
- [ ] **Velocity rotation** — `exit_v = rotate(entry_v, angle_between(normals))`.
      This single transform is where portal engines get their reputation; this is
      the interesting part, don't shortcut it.
- [ ] Reset `prev_x`/`prev_y` on teleport so the interpolation streak guard
      doesn't fire on a legitimate portal jump.
- [ ] Defer: recursive rendering / see-through portals (hard, skip for v1).

### Enemies

- [ ] **Circle-vs-AABB collision** — clamp player center to orb, compare dist² to r².
      ~6 lines. Gives "touch hazard → die/respawn."
- [ ] **Wire `respawn()` to hazard contact.** `respawn()` exists; call it on
      orb-player overlap. Decide per model: reset all timers? preserve facing?
- [ ] **Chasers** — give a hazard a velocity toward player instead of ping-pong
      range. Basic steering: `v = normalize(player - self) * speed`.
- [ ] **Patrollers** — extend existing ping-pong orbs to waypoint lists.
- [ ] Later: state machines, telegraphs, attack timing (this is where it stops
      being "feel sandbox" and becomes "game," decide if you want to go there).

---

## 🏗️ Infrastructure / polish

- [ ] **Headless test harness** — `engine` + `level` have zero rendering deps now.
      Integration tests: run N fixed ticks with scripted input, assert final
      position / velocity. Regression safety for feel changes.
- [ ] **Determinism check** — same input sequence + same ticks = same result.
      Should already hold; a test locks it in.
- [ ] **Debug overlay** — vx/vy readout, grounded, coyote/buffer/dash timers,
      `effective_world_scale`, terminal velocity. Toggle with a key.
      (Overlaps with the sidebar readout item above — pick one.)
- [ ] **Reset button / key** — respawn player via UI + `R` key.
- [ ] **State dump** — print full player state to console on a key for analysis.
- [ ] **Long runway level** — third `LevelId` variant (~2400×600, no interior
      platforms). For reaching ForceDrag horizontal terminal and testing
      asymmetric gravity without hitting a wall after 1 second. Cheap, data-only.
- [ ] make `drag_surface` an structure property not a movement parameter.

---

## 📚 Reading / reference (for the "behind the curtain" goal)

- [ ] `nolanderc/school-n-` clone — `Ninja.cpp`/`Ninja.h`. Source you're already
      learning from. Read `update()` and `handleCollisions()` side by side.
- [ ] Quake `PM_Accelerate` / `PM_AirAccelerate` (~40 lines of C) — canonical
      air-strafe / bunny-hop physics. Relevant again now that you like ForceDrag:
      Quake's model is also force-based, just with a directional projection
      instead of drag. Different equilibrium mechanism, same family.
- [ ] `Doom Eternal` speedrun FPS-dependence discussions (slope boost, super jump,
      mouse-wheel jump) — case study in simulation-tied-to-render bugs.
- [ ] "Fix Your Timestep!" (Gaffer On Games) — canonical fixed-timestep +
      interpolation writeup.
- [ ] Hollow Knight movement feel analyses — concrete numbers for asymmetric
      gravity, jump cut, apex hang.
- [ ] Ghostrunner movement breakdowns — dash momentum, slide, wall-run numbers.

---

## 🚫 Explicitly out of scope (for now)

- 3D anything
- Networking / rollback
- Audio
- Asset pipeline / sprites / animation
- Quake-style directional air control (still not the goal — but ForceDrag is
  now clearly the family you like, so if you want air-strafing later, revisit)
- Swept collision (only needed if speeds get high enough to tunnel; Ghostrunner
  speeds may revisit; ForceDrag terminal is also a candidate)
