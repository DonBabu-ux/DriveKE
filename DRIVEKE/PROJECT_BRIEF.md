PROJECT: DRIVE KE — THE EAST AFRICAN DRIVING EXPERIENCE

ROLE AND RESPONSIBILITY

You are the lead Unity game developer, 3D technical artist, gameplay engineer, UI/UX designer, vehicle physics engineer, sound designer and Android optimization specialist.

Your responsibility is to build a complete, playable, production-quality 3D mobile driving simulator called DRIVE KE.

This is not a simple driving demo, static 3D scene, visual mockup or collection of disconnected screens.

Build a functional game with real vehicle physics, interactive environments, AI traffic, missions, progression, vehicle ownership, customization, audio, animations, menus and persistent player data.

Do not simulate functionality using decorative buttons. Every visible interactive element must perform its advertised action.

==================================================
1. GAME IDENTITY AND DESIGN DIRECTION
==================================================

Game title: DRIVE KE
Subtitle: The East African Driving Experience.

Create an original fictional driving simulator with its own visual identity.

The experience should combine:
- Realistic 3D vehicle simulation.
- Driving school challenges.
- City driving.
- Career progression.
- Vehicle collection.
- Vehicle customization.
- Passenger transportation.
- Delivery missions.
- Free driving.
- Traffic law enforcement.
- Vehicle maintenance and fuel management.

Visual direction:
- Realistic 3D environments.
- Premium mobile-game presentation.
- Natural lighting.
- Detailed but optimized vehicle models.
- High-quality road surfaces.
- Believable vehicle proportions.
- Smooth camera movement.
- Polished interface.
- Professional typography.
- Consistent visual language.

Avoid:
- Flat 2D-looking environments.
- Primitive placeholder vehicles.
- Oversized UI buttons.
- Excessive gradients.
- Cartoon-like graphics unless specifically used for a cosmetic.
- Fake 3D objects.
- Static traffic.
- Unnecessary visual clutter.

Use an original DRIVE KE visual identity, with a restrained combination of dark charcoal, white and distinctive orange or electric-blue accents.

Do not copy copyrighted vehicle branding, logos, maps, music or proprietary assets from existing games.

==================================================
2. TECHNICAL FOUNDATION
==================================================

Engine: Unity.
Language: C#.
Rendering: Universal Render Pipeline.
Platform: Android first.
Orientation: Landscape.
Input: Touch controls with optional tilt steering.
Physics: Unity Rigidbody and WheelCollider, or a properly implemented alternative vehicle physics system.
Audio: Unity Audio Mixer.
Animation: Unity Animator.
UI: Unity Canvas and TextMeshPro.
Data: JSON or ScriptableObject-based configuration, with persistent save management.

Use modular architecture.

Required core systems:

- GameManager.
- SceneManagerController.
- PlayerProfileManager.
- VehicleManager.
- VehiclePhysicsController.
- VehicleInputController.
- CameraController.
- TrafficManager.
- TrafficAIController.
- MissionManager.
- MissionObjectiveSystem.
- EconomyManager.
- ProgressionManager.
- DamageSystem.
- FuelSystem.
- GarageManager.
- CustomizationManager.
- DriverManager.
- AudioManager.
- WeatherManager.
- SaveSystem.
- UIManager.
- SettingsManager.
- PerformanceManager.

Use events or clear interfaces for communication between systems.

Avoid a single enormous script.

Use ScriptableObjects for:
- Vehicle specifications.
- Mission definitions.
- Driver definitions.
- Upgrade configurations.
- Economy balancing.
- Audio configuration.
- Environment configurations.

All systems must be connected and testable.

==================================================
3. PROJECT STRUCTURE
==================================================

Create an organized Unity project:

Assets/
  DRIVEKE/
    Art/
      Vehicles/
      Characters/
      Environments/
      Roads/
      Props/
      Materials/
      Textures/
      VFX/
    Audio/
      Engines/
      Environment/
      UI/
      Music/
      Traffic/
    Animations/
    Prefabs/
      Vehicles/
      Traffic/
      Characters/
      UI/
      Environment/
      Effects/
    Scenes/
    Scripts/
      Core/
      Vehicle/
      Camera/
      Traffic/
      Missions/
      Economy/
      Garage/
      Customization/
      Drivers/
      Audio/
      Environment/
      UI/
      Save/
      Settings/
      Optimization/
    ScriptableObjects/
    UI/
      Fonts/
      Icons/
      Sprites/
    Resources/
    Settings/

Maintain consistent naming conventions.

Keep all assets, scripts and scenes inside the project.

Do not create unnecessary duplicate scripts or systems.

==================================================
4. SCENE-BY-SCENE IMPLEMENTATION
==================================================

Create the following independent scenes.

SCENE 01: BOOT / INITIALIZATION

Purpose:
Initialize the game and load player data.

Requirements:
- Display DRIVE KE logo.
- Show loading animation.
- Initialize audio.
- Load saved player profile.
- Load owned vehicles.
- Restore settings.
- Check save integrity.
- Initialize game services.
- Transition to main menu.

Never show a permanently frozen loading screen.

Provide useful loading progress.

SCENE 02: MAIN MENU

Create a premium 3D main menu.

Background:
A detailed 3D showroom or city environment.

Show the player's selected vehicle in the background.

The vehicle should:
- Have idle lighting.
- Have subtle environmental reflections.
- Be positioned with attractive cinematic composition.
- Support smooth camera movement.

Main navigation:

PLAY
CAREER
FREE DRIVE
GARAGE
DEALERSHIP
DRIVERS
MISSIONS
SETTINGS

Player information:
- Username.
- Driver level.
- XP.
- Available cash in KSh.
- Owned vehicle count.
- Current selected vehicle.

Interactions:
- Buttons animate when pressed.
- Smooth transitions between menus.
- Menu music plays.
- Back navigation works.
- Display loading feedback when entering gameplay.

SCENE 03: CITY GAMEPLAY

This is the most important scene.

Orientation:
Landscape only.

Camera:
Third-person chase camera by default.

Player vehicle positioning:
Lower-middle area of the screen.

Road:
Occupies most of the screen.

World:
Visible city surroundings, traffic and distant environment.

Create a realistic 3D driving environment.

Gameplay HUD:

TOP LEFT:
- Driver level.
- XP progress.
- Current mission.

TOP CENTER:
- Speedometer.
- Current speed in km/h.
- Speed limit.
- Gear indicator.
- Vehicle condition.

TOP RIGHT:
- Money.
- Mission timer.
- Mini-map.
- Pause button.

BOTTOM LEFT:
- Steering wheel.
- Left indicator.
- Right indicator.
- Optional hazard lights.

BOTTOM RIGHT:
- Accelerator.
- Brake.
- Handbrake.
- Gear controls if manual transmission is selected.

Additional:
- Camera switch.
- Horn.
- Headlight switch.
- Reverse indicator.
- Navigation indicator.

Every control must work.

The HUD must scale properly across different Android screen sizes and aspect ratios.

Respect Android safe areas.

SCENE 04: PAUSE MENU

When paused:
- Freeze gameplay simulation.
- Stop mission timer.
- Display Resume.
- Restart mission.
- Settings.
- Return to main menu.

Do not allow vehicles to continue moving while the game is paused.

SCENE 05: GARAGE

Create a fully 3D vehicle garage.

The selected vehicle is placed inside a showroom.

Allow:
- Swipe to rotate vehicle.
- Pinch to zoom.
- Smooth camera movement.
- Vehicle selection.
- Vehicle inspection.
- Headlight testing.
- Brake-light testing.
- Engine start.
- Vehicle paint changes.
- Wheel changes.
- Performance upgrades.
- Vehicle repairs.

Garage sections:
MY VEHICLES
CUSTOMIZATION
PERFORMANCE
REPAIRS
VEHICLE DETAILS

SCENE 06: DEALERSHIP

Show purchasable vehicles.

Each vehicle needs:
- 3D preview.
- Name.
- Price.
- Specifications.
- Performance statistics.
- Purchase button.
- Ownership status.

Prevent purchases when the player has insufficient money.

Confirm purchases before deducting currency.

SCENE 07: DRIVING SCHOOL

Create a driving school environment with:
- Training tracks.
- Parking bays.
- Cones.
- Road markings.
- Traffic signs.
- Traffic lights.
- Junctions.
- Pedestrian crossings.

Provide progressively difficult lessons.

SCENE 08: MISSION RESULTS

After each mission display:
- Mission name.
- Completion status.
- Distance.
- Time.
- Collisions.
- Traffic violations.
- Fuel consumption.
- Passenger comfort where applicable.
- Stars.
- Score.
- Cash earned.
- XP earned.

Buttons:
RETRY
NEXT MISSION
CONTINUE
GARAGE

==================================================
5. VEHICLE PHYSICS SYSTEM
==================================================

Create realistic vehicle handling.

Each vehicle must have:
- Rigidbody.
- Four wheels.
- Wheel colliders.
- Suspension.
- Steering.
- Acceleration.
- Braking.
- Reverse.
- Handbrake.
- Gear system.
- Engine RPM.
- Speed calculation.
- Tire friction.
- Weight distribution.

Implement:
- Realistic acceleration curves.
- Different braking distances.
- Different steering responses.
- Suspension movement.
- Vehicle body roll.
- Tire grip.
- Traction loss.
- Controlled drifting where appropriate.
- Collision response.

Vehicles must feel different.

Avoid arcade-like instant acceleration and unrealistic turning.

Support:
- Automatic transmission.
- Optional manual transmission.

Vehicle physics must remain stable at mobile frame rates.

==================================================
6. VEHICLE CAMERA SYSTEM
==================================================

Provide five camera modes.

1. THIRD-PERSON CHASE

Camera behind vehicle.
Smooth following.
Adjustable distance.
Camera damping.
Speed-sensitive FOV.

2. CLOSE CHASE

Closer camera.
Vehicle occupies more screen space.

3. FRONT CAMERA

Camera positioned toward the front of the vehicle.

4. COCKPIT CAMERA

Actual vehicle interior.
Dashboard.
Steering wheel.
Mirrors.
Windshield.
Visible driver hands.
Working instruments where feasible.

5. FIRST-PERSON DRIVER CAMERA

Eye-level driver perspective.

Camera transitions must animate smoothly.

Support camera shake settings.

==================================================
7. VEHICLE COLLECTION
==================================================

Create fictional vehicle brands and models.

Initial dealership:

MAMBA 100
Category: Compact hatchback.
Price: FREE.
Role: Starter vehicle.

MAMBA SEDAN
Category: Sedan.
Price: KSh 180,000.

MAMBA SPORT
Category: Sports sedan.
Price: KSh 450,000.

SAFARI SUV
Category: SUV.
Price: KSh 850,000.

EXECUTIVE
Category: Luxury sedan.
Price: KSh 1,500,000.

These are initial fictional designations, not real-world market valuations.

Each vehicle must have unique:
- Acceleration.
- Maximum speed.
- Handling.
- Braking.
- Weight.
- Durability.
- Fuel capacity.
- Fuel efficiency.
- Engine sound.
- Interior.
- Exterior design.

The vehicle specifications must actually affect gameplay.

==================================================
8. CUSTOMIZATION SYSTEM
==================================================

BODY:
- Paint.
- Front bumper.
- Rear bumper.
- Spoiler.
- Mirrors.
- Wheels.
- Rims.
- Headlights.
- Taillights.
- Windows.

PERFORMANCE:
- Engine.
- Brakes.
- Tires.
- Suspension.
- Transmission.

COSMETIC:
- Decals.
- Number plates.
- Interior trim.
- Steering wheel.
- Seat designs.

Changes must be visible on the actual 3D vehicle.

Use modular vehicle prefabs and compatible customization slots.

Performance upgrades must affect physics.

Cosmetic upgrades must not accidentally affect vehicle performance.

==================================================
9. DRIVER SYSTEM
==================================================

Implement selectable drivers.

Characters:
- Male drivers.
- Female drivers.
- Different hairstyles.
- Different outfits.
- Different skin tones.
- Different facial appearances.

Each driver should have:
- Character model.
- Avatar.
- Outfit.
- Animation controller.
- Unlock status.

In gameplay:
- Driver must appear seated inside the vehicle.
- Hands should follow steering wheel rotation.
- Body should respond subtly to braking.
- Body should respond to turning.
- Character positioning should match vehicle interior.

Support different vehicle interior layouts.

Do not use floating characters or badly positioned hands.

==================================================
10. EAST AFRICAN CITY ENVIRONMENT
==================================================

Create a fictional Kenyan-inspired city.

It must feel like an actual inhabited urban environment.

Traffic drives on the LEFT.

Create:
- Main roads.
- Secondary roads.
- Intersections.
- Roundabouts.
- Highways.
- Bridges.
- Side roads.
- Parking areas.
- Petrol stations.
- Residential estates.
- Commercial areas.
- Markets.
- Schools.
- Offices.
- Bus terminals.

Buildings:
- Apartments.
- Shops.
- Restaurants.
- Warehouses.
- Houses.
- Offices.

Street elements:
- Road signs.
- Streetlights.
- Traffic lights.
- Sidewalks.
- Fences.
- Trees.
- Bus stops.
- Pedestrian crossings.
- Road markings.

East African vehicles:
- Matatus.
- Bodabodas.
- Tuk-tuks.
- Taxis.
- Buses.
- Trucks.
- Private vehicles.

Create original fictional vehicle designs.

Matatus can have colorful artistic decorations, without copying real operator brands.

Environment must not feel empty.

Use modular environment prefabs.

Implement Level of Detail and occlusion culling.

==================================================
11. TRAFFIC AI
==================================================

Create intelligent traffic.

AI vehicles must:
- Follow road lanes.
- Maintain safe distances.
- Accelerate.
- Brake.
- Stop at red lights.
- React to green lights.
- Turn at junctions.
- Navigate roundabouts.
- Change lanes when appropriate.
- Avoid collisions.
- Respect road direction.
- Spawn and despawn based on player distance.

Traffic should use a road network or waypoint graph.

Do not allow AI cars to drive randomly through buildings.

Use pooling rather than constantly creating and destroying vehicles.

Implement traffic density settings.

==================================================
12. PEDESTRIAN SYSTEM
==================================================

Create pedestrians for appropriate urban areas.

Pedestrians should:
- Walk along sidewalks.
- Wait at crossings.
- Cross roads safely.
- Follow navigation paths.
- Play idle and walking animations.

Optimize pedestrian simulation.

Do not overload low-end Android devices with unnecessary active agents.

==================================================
13. MISSION SYSTEM
==================================================

Implement a data-driven mission system.

Mission types:

A. PARKING TEST
Objective:
Park inside a marked parking space.
Avoid collisions.
Stay within the marked boundaries.

B. PASSENGER PICKUP
Objective:
Reach pickup location.
Stop at the correct location.
Wait for passenger boarding.
Drive to destination.
Maintain passenger comfort.

C. DELIVERY
Objective:
Collect a package.
Reach delivery destination before timer expires.
Avoid excessive collisions.

D. TRAFFIC TEST
Objective:
Drive a specified distance.
Avoid traffic violations.
Obey traffic lights.
Maintain speed limits.

E. HIGHWAY
Objective:
Maintain a specified speed for a specified period.
Avoid dangerous driving.

F. EMERGENCY
Objective:
Reach destination within time limit.
Penalize dangerous collisions.

G. DRIVING SCHOOL
Objective:
Complete driving exercises.
Use indicators.
Stop at signs.
Park accurately.
Reverse safely.
Navigate junctions.

H. FREE DRIVE
Objective:
Explore the city.
No mandatory mission timer.

Each mission must have:
- Unique identifier.
- Name.
- Description.
- Starting location.
- Destination.
- Objectives.
- Completion conditions.
- Failure conditions.
- Reward.
- XP.
- Unlock requirements.

Mission objectives must be tracked in real time.

==================================================
14. SCORING SYSTEM
==================================================

Evaluate:
- Distance.
- Completion time.
- Traffic violations.
- Collisions.
- Parking accuracy.
- Driving smoothness.
- Passenger comfort.
- Objective completion.

Example results:

MISSION COMPLETE

Distance: 2.8 km
Time: 03:42
Traffic violations: 0
Collisions: 0
Passenger comfort: 96%

Rating: 5 stars

Score: 8,450
Reward: KSh 1,250
XP: 320

Implement actual scoring calculations.

==================================================
15. PLAYER PROGRESSION
==================================================

Create a driver ranking system.

LEVEL 1: LEARNER
LEVEL 2: LICENSED DRIVER
LEVEL 3: PROFESSIONAL DRIVER
LEVEL 4: TAXI DRIVER
LEVEL 5: ELITE DRIVER

XP unlocks:
- Vehicles.
- Missions.
- City districts.
- Customization.
- Drivers.
- Upgrades.

Use configurable XP requirements.

Display progress bars and level-up animations.

==================================================
16. ECONOMY SYSTEM
==================================================

Game currency: Kenyan Shillings (KSh).

Players earn currency from:
- Missions.
- Driving school.
- Delivery work.
- Passenger transportation.
- Career milestones.

Players spend money on:
- Vehicles.
- Repairs.
- Fuel.
- Performance upgrades.
- Cosmetic customization.
- Driver cosmetics.

All transactions must be validated.

Prevent duplicate rewards and accidental double purchases.

Persist all economy changes safely.

==================================================
17. VEHICLE DAMAGE SYSTEM
==================================================

Vehicle condition: 0–100%.

Collision damage depends on:
- Collision speed.
- Impact direction.
- Impact force.
- Object type.

At different damage levels:
- Performance decreases.
- Engine condition deteriorates.
- Vehicle panels show damage.
- Bumpers become visibly damaged.
- Headlights can break where supported.

Display vehicle health.

Add repair options in garage.

Repair cost must be calculated from actual damage.

Example:
Repair cost: KSh 1,800.

Do not use damage as a purely decorative percentage.

==================================================
18. FUEL SYSTEM
==================================================

Implement fuel consumption.

Consumption depends on:
- Distance.
- Engine type.
- Acceleration.
- Vehicle weight.
- Driving conditions.

Show fuel gauge.

Create petrol stations.

At a station:
- Player stops.
- Refueling interaction appears.
- Fuel quantity is displayed.
- Cost is calculated.
- Player confirms payment.

Persist fuel levels.

Allow fuel consumption to be disabled in settings.

==================================================
19. WEATHER AND ENVIRONMENT
==================================================

Implement:
- Clear weather.
- Cloudy weather.
- Rain.
- Fog.

Implement:
- Day and night cycle.
- Sun position.
- Dynamic lighting.
- Headlights.
- Brake lights.
- Indicators.
- Shadows.
- Wet road surfaces.
- Puddles.
- Windshield rain.
- Tire particles.
- Dust.
- Tire smoke.
- Collision particles.

Rain should affect tire grip if the physics system supports it.

Weather transitions must be smooth.

Keep effects scalable for Android performance.

==================================================
20. AUDIO SYSTEM
==================================================

Implement separate audio channels.

VEHICLE:
- Engine idle.
- Engine acceleration.
- RPM-dependent engine pitch.
- Gear changes.
- Braking.
- Tire squeal.
- Horn.
- Collision.
- Indicator sounds.

ENVIRONMENT:
- Traffic ambience.
- Pedestrians.
- Birds.
- Wind.
- Rain.
- City ambience.

UI:
- Button clicks.
- Mission completion.
- Currency rewards.
- Unlock sounds.
- Level-up.
- Warnings.

MUSIC:
- Main menu.
- Garage.
- Gameplay.
- Mission results.

Provide independent volume controls.

Do not use copyrighted commercial music without permission.

==================================================
21. USER INTERFACE AND UX
==================================================

Use a coherent premium game UI.

==================================================
CONTINUATION: MASTER VISUAL ASSET PRODUCTION PROMPT
==================================================

DRIVE KE — MASTER VISUAL ASSET PRODUCTION PROMPT

ROLE

Act as a professional AAA-style game concept artist, 3D environment artist, vehicle designer, character artist, UI/UX designer and technical art director.

Your task is to create the complete visual asset library for DRIVE KE, a realistic East African mobile driving simulator.

The visual assets must be designed for actual Unity game integration, not merely for promotional posters.

1. VISUAL IDENTITY

Game title: DRIVE KE

Visual direction:

- Realistic 3D.
- Premium mobile simulator.
- Modern urban environment.
- Natural materials and lighting.
- Realistic vehicle proportions.
- High-quality textures.
- Consistent art direction.
- Authentic East African atmosphere.

Avoid cartoon graphics, artificial-looking environments, excessive glow, generic AI artwork and inconsistent vehicle designs.

2. VEHICLE ASSETS

Create individual vehicle concepts and production assets.

Required vehicles:

1. Mamba 100 — compact hatchback.
2. Mamba Sedan — executive sedan.
3. Mamba Sport — sports sedan.
4. Safari SUV — modern SUV.
5. Executive — luxury sedan.

For EACH vehicle, produce:

- Front view.
- Rear view.
- Left-side view.
- Right-side view.
- Front three-quarter view.
- Rear three-quarter view.
- Interior dashboard.
- Steering wheel.
- Seats.
- Engine compartment.
- Wheel and tire design.
- Headlight design.
- Taillight design.
- Open-door reference.
- Damage-state references.

Maintain identical proportions and design identity across all views.

The vehicles must be suitable for conversion into actual 3D models.

Create modular parts:

- Front bumper.
- Rear bumper.
- Doors.
- Mirrors.
- Spoilers.
- Wheels.
- Headlights.
- Taillights.
- Windows.
- Interior components.

3. EAST AFRICAN CITY ASSETS

Create a fictional Kenyan-inspired city.

Produce individual visual references for:

- Modern Nairobi-inspired business district.
- Residential estates.
- Commercial streets.
- Shopping centres.
- Small roadside shops.
- Petrol stations.
- Schools.
- Hospitals.
- Office buildings.
- Apartment buildings.
- Markets.
- Bus terminals.
- Bridges.
- Roundabouts.
- Highways.
- Parking areas.

Street assets:

- Kenyan-style road signs.
- Traffic lights.
- Road markings.
- Streetlights.
- Sidewalks.
- Fences.
- Trees.
- Bus stops.
- Road barriers.
- Pedestrian crossings.

Use left-hand traffic.

4. EAST AFRICAN TRAFFIC VEHICLES

Create original designs for:

- Matatus.
- Bodabodas.
- Tuk-tuks.
- Public buses.
- Taxis.
- Delivery vans.
- Pickup trucks.
- Heavy trucks.
- Private cars.

Matatus should have distinctive colourful decoration, realistic proportions and original fictional branding.

5. CHARACTER ASSETS

Create a consistent driver character collection.

Include:

- Male drivers.
- Female drivers.
- Different skin tones.
- Different hairstyles.
- Different clothing.
- Different facial appearances.

For each character create:

- Front reference.
- Side reference.
- Back reference.
- Seated driving pose.
- Steering pose.
- Braking reaction pose.
- Idle pose.

Characters must be designed to fit inside vehicle cockpits.

6. ENVIRONMENT AND WEATHER ASSETS

Create visual references for:

- Sunny daytime.
- Cloudy weather.
- Heavy rain.
- Fog.
- Sunset.
- Night driving.
- Wet asphalt.
- Water puddles.
- Dust.
- Tire smoke.
- Headlight illumination.
- Streetlight illumination.

Create individual seamless material references for:

- Asphalt.
- Concrete.
- Pavement.
- Road markings.
- Grass.
- Soil.
- Brick.
- Glass.
- Metal.
- Vehicle paint.

7. USER INTERFACE ASSETS

Create a unified DRIVE KE interface system.

Required screens:

- Splash screen.
- Main menu.
- Gameplay HUD.
- Vehicle garage.
- Vehicle dealership.
- Customization screen.
- Driver selection.
- Mission selection.
- Mission results.
- Player profile.
- Settings.
- Pause menu.
- Loading screen.

Gameplay HUD components:

- Speedometer.
- RPM gauge.
- Gear indicator.
- Fuel gauge.
- Vehicle health.
- Mini-map.
- Mission objective.
- Cash display.
- XP display.
- Steering wheel.
- Accelerator.
- Brake.
- Handbrake.
- Indicators.
- Camera button.
- Pause button.

Create individual transparent UI elements and icons.

Do not generate the complete HUD as a single flattened image. Each element must be independently usable.

8. 3D GARAGE AND SHOWROOM

Create visual references for:

- Premium indoor showroom.
- Vehicle display platform.
- Garage workshop.
- Repair station.
- Customization bay.
- Vehicle inspection lighting.

Include different camera angles and realistic lighting.

9. ASSET OUTPUT REQUIREMENTS

IMPORTANT:

Concept images are references, not finished 3D game assets.

For actual Unity implementation, generate or obtain:

- FBX or GLB 3D models.
- PNG or TGA textures.
- PBR material maps.
- Normal maps.
- Metallic maps.
- Roughness maps.
- Transparent PNG UI elements.
- Sprite sheets where appropriate.
- Animation-ready character models.
- Rigged vehicles where necessary.

Use Blender for 3D modelling and export.

Use consistent naming conventions.

All vehicle models must have appropriate pivots and separate wheels.

All characters intended for animation must be rigged.

Textures should be optimized for mobile.

10. VISUAL CONSISTENCY RULES

- One consistent art direction throughout.
- Do not redesign the same vehicle between assets.
- Maintain consistent proportions.
- Use realistic materials.
- Keep textures appropriate for mobile.
- Use original fictional branding.
- Avoid copyrighted vehicle logos.
- Avoid watermarks.
- Do not include irrelevant text inside 3D asset references.

FINAL OBJECTIVE

Deliver a complete visual production library for DRIVE KE.

The result must provide enough visual information for a Unity development team to create the actual vehicles, characters, environments, interface and effects.

Generate assets individually and organize them by category.

Never substitute a promotional poster for production assets.
