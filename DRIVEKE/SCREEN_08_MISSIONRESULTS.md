# Screen 08 — Mission Results

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Landscape, full-screen results screen. Centered panel with mission summary, stats, rating, and reward. Background shows the final state of the mission environment (frozen). Bottom bar with action buttons.

## 2. Background environment

The frozen 3D mission environment remains visible behind a semi-transparent overlay. The player's vehicle is visible at its final position. No environment changes.

## 3. 3D objects

None new. The existing mission environment is frozen in place.

## 4. UI components

### 4.1. Top Section — Mission Header
- **Mission name**: Large bold text.
- **Completion status**: "MISSION COMPLETE" or "MISSION FAILED" with color (green/red).
- **Star rating**: 1-3 stars animated in.

### 4.2. Middle Section — Stats
- **Distance**: "2.8 km"
- **Time**: "03:42"
- **Traffic violations**: "0"
- **Collisions**: "0"
- **Parking accuracy**: "96%" (where applicable)
- **Passenger comfort**: "96%" (where applicable)
- **Fuel consumption**: "2.3 L"
- **Driving smoothness**: "94%"

### 4.3. Bottom Section — Rewards
- **Score**: "8,450"
- **Cash earned**: "KSh 1,250"
- **XP earned**: "320 XP"
- **Level up notification**: If applicable.

### 4.4. Action Buttons
- **RETRY**: Restart the mission.
- **NEXT MISSION**: Load next mission (if unlocked).
- **CONTINUE**: Return to Main Menu.
- **GARAGE**: Go to Garage.

## 5. Colours and materials

- **Success**: Green `#27AE60` for "MISSION COMPLETE".
- **Failure**: Red `#E5484D` for "MISSION FAILED".
- **Stars**: Gold `#FFD700` for earned stars, gray `#8A94A6` for unearned.
- **Score text**: Orange `#FF6B18` for emphasis.
- **Reward text**: White `#F5F7FA` with orange accent.
- **Panel**: `#151A20` with 95% opacity.

## 6. Animations

- **Fade in**: Overlay fades in over 0.3s.
- **Title slide**: Title slides down from top.
- **Stats reveal**: Stats animate in one by one (0.1s delay each).
- **Star award**: Stars scale in with bounce (0.2s delay each).
- **Reward counter**: Score/cash/XP count up from 0 to final value.
- **Level up**: If leveled up, special animation with particle burst.

## 7. Interactions

- **RETRY**: Reloads the mission scene.
- **NEXT MISSION**: Loads the next mission (if unlocked and available).
- **CONTINUE**: Returns to Main Menu.
- **GARAGE**: Opens Garage scene.

## 8. Relationship with underlying game systems

- **MissionManager**: Provides mission name, completion status, objectives.
- **ScoringSystem**: Provides all stats (distance, time, violations, collisions, accuracy, comfort, fuel, smoothness).
- **EconomyManager**: Processes cash reward.
- **ProgressionManager**: Processes XP reward, checks for level up.
- **SaveSystem**: Persists mission completion, rewards, XP, cash.
- **SceneManagerController**: Handles scene transitions.