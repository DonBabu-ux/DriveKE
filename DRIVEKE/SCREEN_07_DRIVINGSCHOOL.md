# Screen 07 — Driving School

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen 3D driving school environment. Training track occupies most of the screen. Left panel shows lesson list and progress. Right panel shows current exercise instructions and scoring. Bottom bar for controls.

## 2. Background environment

A dedicated driving school compound with:
- Training tracks (straight, curves, figure-8, slalom).
- Parking bays with marked spaces.
- Cones, barriers, road markings.
- Traffic signs and lights.
- Pedestrian crossings.
- Junctions and roundabouts (miniature).
- Instructor vehicle (optional, follows player).

## 3. 3D objects

- **Player vehicle**: Same as city gameplay, but in training environment.
- **Cones**: Red/white traffic cones for slalom and parking exercises.
- **Parking bays**: Marked spaces with clear boundaries.
- **Traffic signs**: Stop, yield, speed limit, turn signs.
- **Traffic lights**: Working signals for junction exercises.
- **Road markings**: Lane lines, crosswalks, stop lines.
- **Instructor vehicle**: Optional AI vehicle that demonstrates exercises.

## 4. UI components

### 4.1. Left Panel — Lesson List
- Scrollable list of lessons with difficulty indicators.
- Current lesson highlighted.
- Completion status (locked/unlocked/completed with stars).

### 4.2. Right Panel — Exercise Info
- Lesson name and description.
- Current exercise instructions.
- Progress bar for exercise completion.
- Score display (accuracy, time, violations).
- Star rating (1-3 stars).

### 4.3. Bottom Bar
- Standard vehicle controls (steering, accelerator, brake, indicators).
- Camera switch button.
- Pause button.
- Hint button (shows visual guide for current exercise).

### 4.4. Top Bar
- Driving School title.
- Lesson progress (e.g., "Lesson 3 of 8").
- Currency display.

## 5. Colours and materials

- **Track surface**: Light gray asphalt `#B0B0B0` (clean training surface).
- **Cones**: Red `#E5484D` and white `#FFFFFF`.
- **Parking bays**: Blue `#22C1F2` markings.
- **UI panels**: `#151A20` with 95% opacity.
- **Success**: Green `#27AE60` for completed exercises.
- **Failure**: Red `#E5484D` for failed exercises.

## 6. Animations

- **Cone hit**: Cone flies away with physics, red flash.
- **Parking success**: Green checkmark, vehicle highlight.
- **Exercise transition**: Fade out/in between exercises.
- **Star award**: Stars animate in with scale bounce.

## 7. Interactions

- **Lesson selection**: Tap lesson → loads training track.
- **Exercise execution**: Follow instructions (park, slalom, stop at sign, etc.).
- **Hint**: Tap hint → shows visual guide (ghost vehicle, arrow path).
- **Retry**: Tap retry → restarts exercise.
- **Next lesson**: Tap next → advances to next lesson (if unlocked).

## 8. Relationship with underlying game systems

- **MissionManager**: Tracks exercise objectives (parking accuracy, slalom time, sign obedience).
- **VehiclePhysicsController**: Same physics as city gameplay.
- **CameraController**: Same camera modes.
- **ScoringSystem**: Evaluates parking accuracy, time, collisions, violations.
- **ProgressionManager**: Unlocks lessons based on XP/level.
- **EconomyManager**: Rewards cash for completed lessons.
- **SaveSystem**: Persists lesson completion, stars, best scores.