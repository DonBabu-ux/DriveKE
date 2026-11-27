using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Settings;

namespace DRIVEKE.Environment
{
    /// <summary>
    /// Manages weather: clear, cloudy, rain, fog.
    /// Also handles day/night cycle and dynamic lighting.
    /// </summary>
    public sealed class WeatherManager : MonoBehaviour
    {
        [Header("Weather State")]
        public WeatherType currentWeather = WeatherType.Clear;
        public WeatherType targetWeather = WeatherType.Clear;
        public float weatherTransitionSpeed = 0.5f; // 0-1 per second
        public float currentTransitionProgress = 1f; // 1 = fully transitioned

        [Header("Time of Day")]
        public TimeOfDay currentTimeOfDay = TimeOfDay.Day;
        public float timeOfDaySpeed = 0.1f; // cycles per minute
        public float currentTime = 0.5f; // 0 = midnight, 0.5 = noon, 1 = midnight
        public bool autoCycleTime = true;

        [Header("Sun")]
        public Light sunLight;
        public float sunIntensityDay = 1.2f;
        public float sunIntensityNight = 0.1f;
        public Color sunColorDay = new Color(1f, 0.95f, 0.85f);
        public Color sunColorNight = new Color(0.4f, 0.5f, 0.8f);
        public float sunAngleDay = 60f;
        public float sunAngleNight = -30f;

        [Header("Sky")]
        public Material skyboxMaterial;
        public Color skyColorDay = new Color(0.53f, 0.81f, 0.92f);
        public Color skyColorNight = new Color(0.05f, 0.05f, 0.15f);
        public Color skyColorRain = new Color(0.3f, 0.3f, 0.35f);
        public Color skyColorFog = new Color(0.7f, 0.7f, 0.75f);

        [Header("Rain")]
        public ParticleSystem rainParticleSystem;
        public float rainIntensity = 0f;
        public float targetRainIntensity = 0f;
        public float rainTransitionSpeed = 1f;
        public AudioSource rainAudioSource;
        public AudioClip rainSound;

        [Header("Fog")]
        public bool fogEnabled = true;
        public float fogDensityClear = 0.001f;
        public float fogDensityRain = 0.02f;
        public float fogDensityFog = 0.05f;
        public Color fogColorClear = new Color(0.8f, 0.85f, 0.9f);
        public Color fogColorRain = new Color(0.4f, 0.4f, 0.45f);
        public Color fogColorFog = new Color(0.7f, 0.7f, 0.75f);

        [Header("Road Materials")]
        public Material dryRoadMaterial;
        public Material wetRoadMaterial;
        public Renderer[] roadRenderers;

        [Header("Puddles")]
        public GameObject[] puddlePrefabs;
        public Transform puddleContainer;
        public int maxPuddles = 20;
        private List<GameObject> activePuddles = new List<GameObject>();

        [Header("Settings")]
        public SettingsManager settings;
        public bool weatherEnabled = true;

        private void Awake()
        {
            if (ServiceLocator.TryGet<SettingsManager>(out var sm))
                settings = sm;
        }

        private void Start()
        {
            // Initialize weather
            SetWeather(currentWeather, true);
            UpdateLighting();
            UpdateFog();
        }

        private void Update()
        {
            if (!weatherEnabled) return;

            // Update time of day
            if (autoCycleTime)
            {
                UpdateTimeOfDay();
            }

            // Update weather transition
            UpdateWeatherTransition();

            // Update rain intensity
            UpdateRainIntensity();

            // Update lighting
            UpdateLighting();

            // Update fog
            UpdateFog();

            // Update road materials
            UpdateRoadMaterials();
        }

        private void UpdateTimeOfDay()
        {
            currentTime += timeOfDaySpeed * Time.deltaTime / 60f; // per minute
            if (currentTime > 1f) currentTime -= 1f;

            // Determine time of day
            if (currentTime < 0.25f)
                currentTimeOfDay = TimeOfDay.Night;
            else if (currentTime < 0.35f)
                currentTimeOfDay = TimeOfDay.Dawn;
            else if (currentTime < 0.65f)
                currentTimeOfDay = TimeOfDay.Day;
            else if (currentTime < 0.75f)
                currentTimeOfDay = TimeOfDay.Dusk;
            else
                currentTimeOfDay = TimeOfDay.Night;
        }

        private void UpdateWeatherTransition()
        {
            if (currentWeather == targetWeather) return;

            currentTransitionProgress += weatherTransitionSpeed * Time.deltaTime;
            if (currentTransitionProgress >= 1f)
            {
                currentTransitionProgress = 1f;
                currentWeather = targetWeather;
            }
        }

        private void UpdateRainIntensity()
        {
            if (targetRainIntensity != rainIntensity)
            {
                rainIntensity = Mathf.MoveTowards(rainIntensity, targetRainIntensity, rainTransitionSpeed * Time.deltaTime);
            }

            // Update particle system
            if (rainParticleSystem != null)
            {
                var emission = rainParticleSystem.emission;
                emission.rateOverTime = rainIntensity * 1000f;

                if (rainIntensity > 0.1f && !rainParticleSystem.isPlaying)
                    rainParticleSystem.Play();
                else if (rainIntensity <= 0.1f && rainParticleSystem.isPlaying)
                    rainParticleSystem.Stop();
            }

            // Update audio
            if (rainAudioSource != null)
            {
                rainAudioSource.volume = rainIntensity * 0.5f;
                if (rainIntensity > 0.1f && !rainAudioSource.isPlaying)
                    rainAudioSource.Play();
                else if (rainIntensity <= 0.1f && rainAudioSource.isPlaying)
                    rainAudioSource.Stop();
            }
        }

        private void UpdateLighting()
        {
            if (sunLight == null) return;

            // Calculate sun angle based on time of day
            float sunAngle = Mathf.Lerp(sunAngleNight, sunAngleDay, Mathf.Sin(currentTime * Mathf.PI * 2f) * 0.5f + 0.5f);

            // Rotate sun
            sunLight.transform.rotation = Quaternion.Euler(sunAngle, 30f, 0f);

            // Adjust intensity
            float intensityMultiplier = Mathf.Sin(currentTime * Mathf.PI * 2f) * 0.5f + 0.5f;
            sunLight.intensity = Mathf.Lerp(sunIntensityNight, sunIntensityDay, intensityMultiplier);

            // Adjust color
            sunLight.color = Color.Lerp(sunColorNight, sunColorDay, intensityMultiplier);

            // Update skybox
            if (skyboxMaterial != null)
            {
                Color skyColor = skyColorDay;
                if (currentWeather == WeatherType.Rain)
                    skyColor = Color.Lerp(skyColorDay, skyColorRain, rainIntensity);
                else if (currentWeather == WeatherType.Fog)
                    skyColor = skyColorFog;
                else if (currentWeather == WeatherType.Cloudy)
                    skyColor = Color.Lerp(skyColorDay, skyColorRain, 0.5f);

                // Night adjustment
                if (currentTimeOfDay == TimeOfDay.Night)
                    skyColor = Color.Lerp(skyColor, skyColorNight, 0.8f);

                skyboxMaterial.SetColor("_Tint", skyColor);
            }
        }

        private void UpdateFog()
        {
            if (!fogEnabled) return;

            float density = fogDensityClear;
            Color color = fogColorClear;

            switch (currentWeather)
            {
                case WeatherType.Rain:
                    density = Mathf.Lerp(fogDensityClear, fogDensityRain, rainIntensity);
                    color = Color.Lerp(fogColorClear, fogColorRain, rainIntensity);
                    break;
                case WeatherType.Fog:
                    density = fogDensityFog;
                    color = fogColorFog;
                    break;
                case WeatherType.Cloudy:
                    density = Mathf.Lerp(fogDensityClear, fogDensityRain, 0.3f);
                    color = Color.Lerp(fogColorClear, fogColorRain, 0.3f);
                    break;
            }

            // Night adjustment
            if (currentTimeOfDay == TimeOfDay.Night)
            {
                density *= 1.5f;
                color = Color.Lerp(color, new Color(0.1f, 0.1f, 0.2f), 0.5f);
            }

            RenderSettings.fog = true;
            RenderSettings.fogMode = FogMode.ExponentialSquared;
            RenderSettings.fogDensity = density;
            RenderSettings.fogColor = color;
        }

        private void UpdateRoadMaterials()
        {
            if (roadRenderers == null || roadRenderers.Length == 0) return;

            // Switch between dry and wet materials based on rain
            if (currentWeather == WeatherType.Rain && rainIntensity > 0.3f)
            {
                foreach (var renderer in roadRenderers)
                {
                    if (renderer != null && wetRoadMaterial != null)
                        renderer.material = wetRoadMaterial;
                }
            }
            else
            {
                foreach (var renderer in roadRenderers)
                {
                    if (renderer != null && dryRoadMaterial != null)
                        renderer.material = dryRoadMaterial;
                }
            }
        }

        /// <summary>
        /// Set the weather type.
        /// </summary>
        public void SetWeather(WeatherType weather, bool immediate = false)
        {
            targetWeather = weather;

            if (immediate)
            {
                currentWeather = weather;
                currentTransitionProgress = 1f;

                // Set rain intensity immediately
                switch (weather)
                {
                    case WeatherType.Clear:
                    case WeatherType.Cloudy:
                        targetRainIntensity = 0f;
                        break;
                    case WeatherType.Rain:
                        targetRainIntensity = 1f;
                        break;
                    case WeatherType.Fog:
                        targetRainIntensity = 0f;
                        break;
                }
                rainIntensity = targetRainIntensity;
            }
            else
            {
                // Set target rain intensity for transition
                switch (weather)
                {
                    case WeatherType.Clear:
                    case WeatherType.Cloudy:
                        targetRainIntensity = 0f;
                        break;
                    case WeatherType.Rain:
                        targetRainIntensity = 1f;
                        break;
                    case WeatherType.Fog:
                        targetRainIntensity = 0f;
                        break;
                }
            }

            GameEvents.RaiseSystemNotice($"Weather changing to: {weather}");
        }

        /// <summary>
        /// Set the time of day.
        /// </summary>
        public void SetTimeOfDay(TimeOfDay time)
        {
            currentTimeOfDay = time;

            switch (time)
            {
                case TimeOfDay.Dawn:
                    currentTime = 0.3f;
                    break;
                case TimeOfDay.Day:
                    currentTime = 0.5f;
                    break;
                case TimeOfDay.Dusk:
                    currentTime = 0.7f;
                    break;
                case TimeOfDay.Night:
                    currentTime = 0.9f;
                    break;
            }

            autoCycleTime = false;
        }

        /// <summary>
        /// Enable/disable auto time cycling.
        /// </summary>
        public void SetAutoCycle(bool enabled)
        {
            autoCycleTime = enabled;
        }

        /// <summary>
        /// Get the current tire grip multiplier based on weather.
        /// </summary>
        public float GetTireGripMultiplier()
        {
            if (!weatherEnabled) return 1f;

            float grip = 1f;

            switch (currentWeather)
            {
                case WeatherType.Rain:
                    grip = Mathf.Lerp(1f, 0.6f, rainIntensity);
                    break;
                case WeatherType.Fog:
                    grip = 0.9f;
                    break;
                case WeatherType.Cloudy:
                    grip = 0.95f;
                    break;
            }

            // Night adjustment
            if (currentTimeOfDay == TimeOfDay.Night)
                grip *= 0.95f;

            return grip;
        }

        /// <summary>
        /// Spawn puddles when raining.
        /// </summary>
        public void SpawnPuddles()
        {
            if (puddlePrefabs == null || puddlePrefabs.Length == 0) return;
            if (puddleContainer == null) return;

            // Limit number of puddles
            if (activePuddles.Count >= maxPuddles) return;

            // Spawn a puddle at a random position on the road
            GameObject prefab = puddlePrefabs[Random.Range(0, puddlePrefabs.Length)];
            Vector3 position = new Vector3(
                Random.Range(-50f, 50f),
                0.01f,
                Random.Range(-50f, 50f));

            GameObject puddle = Instantiate(prefab, position, Quaternion.Euler(90f, 0f, 0f), puddleContainer);
            activePuddles.Add(puddle);
        }

        /// <summary>
        /// Clear all puddles.
        /// </summary>
        public void ClearPuddles()
        {
            foreach (var puddle in activePuddles)
            {
                if (puddle != null)
                    Destroy(puddle);
            }
            activePuddles.Clear();
        }
    }

    /// <summary>
    /// Weather types.
    /// </summary>
    public enum WeatherType
    {
        Clear,
        Cloudy,
        Rain,
        Fog
    }

    /// <summary>
    /// Time of day.
    /// </summary>
    public enum TimeOfDay
    {
        Dawn,
        Day,
        Dusk,
        Night
    }
}