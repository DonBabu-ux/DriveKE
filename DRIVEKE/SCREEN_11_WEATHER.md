# Screen 11 — Weather & Environment System

Screen status: **specified and source skeleton ready; Unity Editor play-test pending**.

## 1. Layout

Weather is a global system affecting the entire game world. No dedicated screen. Weather effects are visible in all gameplay scenes (City Gameplay, Driving School, etc.).

## 2. Background environment

Dynamic weather affects:
- Sky color and cloud coverage.
- Sun position and intensity.
- Road surface (wet/dry).
- Ambient lighting.
- Fog density.
- Rain particles.
- Puddles on road.
- Windshield rain (cockpit/first-person cameras).

## 3. 3D objects

- **Sun**: Directional light with rotating position based on time of day.
- **Skybox**: Procedural or cubemap skybox with day/night transitions.
- **Clouds**: Particle system or mesh-based clouds.
- **Rain**: Particle system for rain droplets.
- **Puddles**: Decal or mesh-based puddles on road surfaces.
- **Fog**: Volumetric or exponential fog.
- **Windshield**: Rain droplets on windshield (for cockpit/first-person cameras).

## 4. UI components

- **Weather icon**: Small icon in HUD showing current weather (sun, cloud, rain, fog).
- **Time of day indicator**: Optional clock display.
- **Weather toggle**: In settings, allows disabling weather effects.

## 5. Colours and materials

- **Clear sky**: Bright blue `#87CEEB` to white.
- **Cloudy sky**: Gray `#B0B0B0` to dark gray.
- **Rain sky**: Dark gray `#4A4A4A` to black.
- **Fog**: White/gray `#D0D0D0` at low density.
- **Wet road**: Darker asphalt `#1A1A1A` with specular highlights.
- **Puddles**: Reflective blue-gray `#4A5A6A`.

## 6. Animations

- **Day/night cycle**: Sun rotates over 10-20 minutes (configurable).
- **Weather transitions**: Smooth 30-60 second transitions between weather states.
- **Rain intensity**: Gradual increase/decrease.
- **Cloud movement**: Slow drift across sky.
- **Lightning**: Optional flash effect (rare).
- **Puddle formation**: Puddles appear gradually during rain.

## 7. Interactions

- **Weather toggle**: Settings toggle to enable/disable weather effects.
- **Time of day**: Can be set in settings or cycles automatically.
- **Rain grip**: Rain affects tire friction (if enabled in settings).

## 8. Relationship with underlying game systems

- **WeatherManager**: Controls weather state, transitions, time of day.
- **Lighting system**: Updates sun position, intensity, color.
- **Road materials**: Switches between dry/wet materials.
- **Particle systems**: Activates/deactivates rain, dust, etc.
- **VehiclePhysicsController**: Adjusts tire friction based on weather.
- **AudioManager**: Plays rain, wind, thunder sounds.
- **SettingsManager**: Reads weather toggle, time of day preference.

## Weather types

1. **Clear**: Bright sun, blue sky, no clouds.
2. **Cloudy**: Overcast, gray sky, no rain.
3. **Rain**: Heavy rain, dark sky, wet roads, puddles.
4. **Fog**: Low visibility, gray/white fog, reduced draw distance.

## Time of day

1. **Dawn**: Orange/pink sky, low sun.
2. **Day**: Bright blue sky, high sun.
3. **Dusk**: Orange/red sky, low sun.
4. **Night**: Dark sky, stars, streetlights, headlights.