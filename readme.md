# Chaikin's Algorithm – Interactive Curve Animation

## 1. Project Overview

The goal of this project is to implement **Chaikin's Corner Cutting Algorithm** using Rust.

Chaikin's Algorithm is a curve-smoothing technique used in computer graphics. It transforms a polygon (a sequence of connected points) into a smooth curve by repeatedly generating new points at 25% and 75% along each line segment.

The application will provide an interactive canvas where users can place control points using the mouse. Once the user presses `Enter`, the application will calculate and animate the smoothing process step by step.

The animation must display 7 iterations of Chaikin's Algorithm and then restart automatically.

## 2. How the Algorithm Works

Given two consecutive points:

- A = (x1, y1)
- B = (x2, y2)

The algorithm generates two new points:

**Q – 25% of the segment**

```text
Qx = 0.75 * x1 + 0.25 * x2
Qy = 0.75 * y1 + 0.25 * y2
```

**R – 75% of the segment**

```text
Rx = 0.25 * x1 + 0.75 * x2
Ry = 0.25 * y1 + 0.75 * y2
```

This operation is repeated for every pair of consecutive points.

For an open curve, the number of generated points is:

```text
New points = 2 * Old points - 2
```

Repeating this process produces increasingly smooth curves.

## 3. Application Requirements

### Canvas

- Display a drawing window.
- Allow users to add control points using the left mouse button.
- Display every selected control point as a small circle.
- Connect the control points to visualize the original polygon.

### Animation

- Pressing `Enter` starts the animation if at least 3 control points exist.
- Calculate and display each iteration of Chaikin's Algorithm.
- Display 7 iterations.
- Restart the animation automatically after the seventh iteration.
- Preserve the original control points.

### Keyboard Controls

| Key | Action |
|---|---|
| Left Mouse Button | Add a control point |
| Enter | Start the animation |
| Escape | Close the application |
| C | Clear the canvas (Bonus) |

### Special Cases

- **0 points:** Nothing happens when Enter is pressed.
- **1 point:** Display only the selected point.
- **2 points:** Display a straight line without animation.
- **3 or more points:** Apply Chaikin's Algorithm and animate the results.

### Bonus Features

- Clear all points and start a new drawing.
- Drag existing control points using the mouse.
- Update the curve when control points are moved.

---

# 4. Team Division – 3 Developers

The project is divided into three independent parts to make development easier and avoid conflicts.

## Developer 1 – Chaikin Algorithm & Unit Tests

**Main responsibility:** Implement the mathematical algorithm.

### Tasks

1. Create the Point structure.
2. Implement the Chaikin algorithm.
3. Generate new points using the 25% and 75% formulas.
4. Handle edge cases.
5. Write unit tests.
6. Ensure that each iteration returns the correct points.

### Files

```text
src/
└── chaikin.rs
```

### Expected structure

```rust
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    // algorithm implementation
}
```

### Unit Tests

- Test the coordinates generated after one iteration.
- Test the number of points after each iteration.
- Test empty input.
- Test one-point input.
- Test two-point input.
- Verify that the algorithm does not crash.

### Deliverable

A working and tested Chaikin algorithm that can receive a list of points and return a new list of smoothed points.

**Important:** Developer 1 must not implement window creation or mouse handling.

---

## Developer 2 – Canvas, Rendering & Mouse Events

**Main responsibility:** Implement the graphical interface and drawing system.

### Tasks

1. Create and initialize the application window.
2. Create the drawing canvas.
3. Handle left mouse button clicks.
4. Convert mouse positions into canvas coordinates.
5. Store the selected control points.
6. Draw each control point as a small circle.
7. Draw lines connecting the original control points.
8. Draw generated curves received from Developer 1.
9. Implement the Escape key to close the window.

### Files

```text
src/
└── canvas.rs
```

### Expected functionality

The canvas must provide functions or methods to:

- Initialize the window.
- Receive mouse input.
- Add control points.
- Draw control points.
- Draw lines and curves.
- Clear the canvas.

### Deliverable

A working canvas where users can draw points and where different sets of points can be rendered.

**Important:** Developer 2 should focus on rendering and input events, not implementing Chaikin's mathematical calculations.

---

## Developer 3 – Animation & Application Integration

**Main responsibility:** Connect the algorithm and canvas to create the complete application.

### Tasks

1. Create the main application entry point.
2. Manage the application state.
3. Receive the control points from the canvas.
4. Call Developer 1's Chaikin function.
5. Calculate and store the 7 iterations.
6. Manage the animation timer.
7. Display the correct iteration on the canvas.
8. Restart the animation after iteration 7.
9. Handle the Enter key.
10. Handle special cases (0, 1 and 2 points).

### Files

```text
src/
└── main.rs
```

### Animation Logic

The application should follow this process:

```text
User adds control points
          |
          v
      Press Enter
          |
          v
   Check number of points
          |
          v
   Generate 7 iterations
          |
          v
    Start animation
          |
          v
     Display Step 1
          |
          v
     Display Step 2
          |
          v
          ...
          |
          v
     Display Step 7
          |
          v
    Restart at Step 1
          |
          v
       Repeat
```

### Deliverable

A complete application that connects the canvas, Chaikin algorithm and animation system.

**Important:** Developer 3 should not rewrite the algorithm or the rendering system. The responsibility is to integrate the existing modules.

---

# 5. Project Structure

The recommended final project structure:

```text
chaikin/
│
├── Cargo.toml
│
├── README.md
│
└── src/
    │
    ├── main.rs
    │
    ├── chaikin.rs
    │
    └── canvas.rs
```

### Module Responsibilities

| File | Responsibility | Developer |
|---|---|---|
| `chaikin.rs` | Mathematical algorithm and Point structure | Developer 1 |
| `canvas.rs` | Window, rendering and mouse events | Developer 2 |
| `main.rs` | Animation, keyboard events and integration | Developer 3 |

---

# 6. How Developers Will Work Together

To avoid integration problems, all developers must agree on shared data structures and function signatures before implementation.

### Shared Point Structure

Developer 1 defines the `Point` structure in `chaikin.rs`.

Developer 2 and Developer 3 must use this same structure rather than creating separate Point structures.

### Communication Between Modules

The expected data flow:

```text
          canvas.rs
              |
              | User control points
              v
           main.rs
              |
              | Calls chaikin()
              v
          chaikin.rs
              |
              | Returns generated points
              v
           main.rs
              |
              | Sends current iteration
              v
          canvas.rs
              |
              v
         Rendered Curve
```

### Integration Rules

- Do not duplicate the Point structure.
- Keep the algorithm independent of the graphics library.
- Agree on function signatures before coding.
- Avoid modifying another developer's module without communication.
- Test each module independently before integration.

---

# 7. Development Order

Recommended development sequence:

| Phase | Developer | Goal |
|---|---|---|
| 1 | Developer 1 | Implement and test Chaikin's Algorithm |
| 2 | Developer 2 | Build the canvas and drawing system |
| 3 | Developer 3 | Implement animation management |
| 4 | All developers | Integrate the modules |
| 5 | All developers | Test the complete application |
| 6 | All developers | Implement bonus features |

Developers 1 and 2 can work simultaneously after agreeing on the shared Point structure and rendering interface.

Developer 3 can prepare the animation architecture while the other modules are being implemented.

---

# 8. Final Checklist

Before submitting the project, verify the following:

- [ ] Canvas window opens correctly.
- [ ] Left mouse button adds control points.
- [ ] Control points are visible as small circles.
- [ ] Original points are connected.
- [ ] Chaikin's Algorithm is implemented correctly.
- [ ] The curve becomes smoother after each iteration.
- [ ] Enter starts the animation.
- [ ] Animation displays 7 iterations.
- [ ] Animation restarts automatically.
- [ ] Empty input is handled correctly.
- [ ] One point is displayed without animation.
- [ ] Two points produce a straight line.
- [ ] Escape closes the window.
- [ ] Unit tests pass.
- [ ] Bonus features work if implemented.

## 9. Important Notes

Chaikin's Algorithm is mandatory. Do not replace it with Bézier curves, Catmull-Rom splines or another curve-generation technique.

The mathematical algorithm, graphical rendering and animation management should remain separated into different modules.

The final result must be an interactive Rust application that demonstrates how Chaikin's Corner Cutting Algorithm transforms user-defined control points into a smooth curve.
