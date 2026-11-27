using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Vehicle;
using DRIVEKE.Profile;
using DRIVEKE.Save;
using DRIVEKE.Core;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Controls the City Gameplay HUD: speedometer, RPM, gear, fuel, health,
    /// mini-map, mission info, cash/XP display, and indicator lights.
    /// Subscribes to GameEvents for live data updates.
    /// </summary>
    public sealed class CityHUDController : MonoBehaviour
    {
        [Header("Speedometer")]
        public Image speedometerBackground;
        public Transform speedometerNeedle;
        public TextMeshProUGUI speedValueText;
        public float maxDisplaySpeed = 200f; // km/h

        [Header("RPM Gauge")]
        public Image rpmFillImage;
        public TextMeshProUGUI rpmValueText;
        public float maxRPM = 6000f;

        [Header("Gear Indicator")]
        public TextMeshProUGUI gearValueText;

        [Header("Fuel Gauge")]
        public Image fuelFillImage;
        public TextMeshProUGUI fuelValueText;

        [Header("Vehicle Health")]
        public Image healthFillImage;
        public Gradient healthGradient;
        public Color healthyColor;
        public Color damagedColor;

        [Header("Mini-Map")]
        public RectTransform miniMapRect;
        public Transform playerMarker;
        public Transform[] waypointMarkers; // simplified road junctions

        [Header("Mission Info")]
        public TextMeshProUGUI missionNameText;
        public Image missionProgressFill;
        public TextMeshProUGUI missionTimerText;

        [Header("Indicators")]
        public GameObject leftIndicatorLight;
        public GameObject rightIndicatorLight;
        public float indicatorFlashRate = 0.5f;

        [Header("Cash/XP")]
        public TextMeshProUGUI cashText;
        public TextMeshProUGUI levelXPText;

        [Header("Settings References")]
        public SettingsManager settings;
        public VehicleManager vehicleManager;
        public PlayerProfileManager profileManager;

        private VehiclePhysicsController vehiclePhysics;
        private float indicatorTimer = 0f;
        private bool leftIndicator = false;
        private bool rightIndicator = false;

        private void Awake()
        {
            // Try to get references if not assigned in inspector
            if (vehicleManager == null)
                vehicleManager = ServiceLocator.Get<VehicleManager>();
            if (profileManager == null)
                profileManager = ServiceLocator.Get<PlayerProfileManager>();
            if (settings == null)
                settings = ServiceLocator.Get<SettingsManager>();

            vehiclePhysics = ServiceLocator.Get<Vehicles.VehicleManager>() 
                ? GetComponentInParent<Vehicles.VehicleManager>().GetComponent<VehiclePhysicsController>() 
                : null;
        }

        private void OnEnable()
        {
            // Subscribe to events
            GameEvents.PlayerXpChanged += OnPlayerXpChanged;
            GameEvents.RaiseSystemNotice += OnSystemNotice; // generic
        }

        private void OnDisable()
        {
            GameEvents.PlayerXpChanged -= OnPlayerXpChanged;
            GameEvents.RaiseSystemNotice -= OnSystemNotice;
        }

        private void Start()
        {
            UpdateLiveData();
        }

        private void Update()
        {
            if (vehiclePhysics == null) return;

            UpdateSpeedometer();
            UpdateRPM();
            UpdateGear();
            UpdateFuel();
            UpdateHealth();
            UpdateIndicators();
            UpdateMiniMap();
        }

        private void UpdateSpeedometer()
        {
            float speedKmh = vehiclePhysics.GetCurrentSpeedKmh();
            float normalized = Mathf.Clamp01(speedKmh / maxDisplaySpeed);

            // Rotate needle
            if (speedometerNeedle != null)
            {
                // Full needle sweep, e.g., 0-180 degrees for 0-200 km/h
                float angle = Mathf.Lerp(0f, 180f, normalized);
                speedometerNeedle.localRotation = Quaternion.Euler(0f, 0f, -angle);
            }

            // Update text
            if (speedValueText != null)
            {
                speedValueText.text = Mathf.RoundToInt(speedKmh).ToString() + " km/h";
            }
        }

        private void UpdateRPM()
        {
            if (vehiclePhysics == null) return;

            float rpm = vehiclePhysics.currentRPM;
            float normalized = Mathf.Clamp01(rpm / maxRPM);

            // Fill amount
            if (rpmFillImage != null)
            {
                rpmFillImage.fillAmount = normalized;
            }

            // Text
            if (rpmValueText != null)
            {
                rpmValueText.text = Mathf.RoundToInt(rpm).ToString() + " RPM";
            }
        }

        private void UpdateGear()
        {
            if (vehiclePhysics == null) return;

            if (gearValueText != null)
            {
                gearValueText.text = "G " + Mathf.RoundToInt(vehiclePhysics.currentGear).ToString();
            }
        }

        private void UpdateFuel()
        {
            if (vehiclePhysics == null) return;

            float fuelPercent = vehiclePhysics.GetFuelLevelPercent();
            if (fuelFillImage != null)
            {
                fuelFillImage.fillAmount = fuelPercent / 100f;
            }

            if (fuelValueText != null)
            {
                fuelValueText.text = fuelPercent.ToString("F1") + "%";
            }
        }

        private void UpdateHealth()
        {
            // Vehicle condition 0-100%, derived from damage system
            // For now, use a simple model based on time/collisions
            // In a full implementation, would read from DamageSystem
            float condition = 100f; // placeholder

            if (healthFillImage != null)
            {
                healthFillImage.fillAmount = condition / 100f;
                healthFillImage.color = healthGradient.Evaluate(condition / 100f);
            }
        }

        private void UpdateIndicators()
        {
            // Handle indicator flashing
            indicatorTimer += Time.deltaTime;

            // Left indicator
            if (leftIndicator)
            {
                if (indicatorTimer >= 0.5f)
                {
                    leftIndicatorLight.SetActive(!leftIndicatorLight.activeSelf);
                    indicatorTimer = 0f;
                }
            }
            else
            {
                leftIndicatorLight.SetActive(false);
            }

            // Right indicator
            if (rightIndicator)
            {
                if (indicatorTimer >= 0.5f)
                {
                    rightIndicatorLight.SetActive(!rightIndicatorLight.activeSelf);
                    indicatorTimer = 0f;
                }
            }
            else
            {
                rightIndicatorLight.SetActive(false);
            }
        }

        private void UpdateMiniMap()
        {
            if (miniMapRect == null || playerMarker == null) return;

            // Simple mini-map: player marker position
            Vector3 screenPos = Camera.main.WorldToScreenPoint(playerMarker.position);
            miniMapRect.anchoredPosition = new Vector2(
                screenPos.x / Screen.width * miniMapRect.rect.width,
                screenPos.y / Screen.height * miniMapRect.rect.height);

            // Could add waypoint markers for upcoming junctions
        }

        private void OnPlayerXpChanged(int level, int xp)
        {
            if (levelXPText != null)
            {
                levelXPText.text = $"L{level} {xp} XP";
            }
        }

        private void OnSystemNotice(string message)
        {
            // Could show transient HUD messages (e.g., "Mission Complete")
            Debug.Log($"HUD Notice: {message}");
        }

        public void UpdateLiveData()
        {
            // Called at startup and whenever player changes vehicle or mission starts
            if (vehiclePhysics != null)
            {
                // Initial update of all HUD elements
                UpdateSpeedometer();
                UpdateRPM();
                UpdateGear();
                UpdateFuel();
                UpdateHealth();
            }

            if (profileManager != null && cashText != null)
            {
                cashText.text = $"KSh {profileManager.CashKSh.ToString("N0")}";
            }

            if (levelXPText != null && profileManager != null)
            {
                levelXPText.text = $"L{profileManager.Level} {profileManager.Xp} XP";
            }
        }

        // Public methods for indicator control
        public void SetLeftIndicator(bool state)
        {
            leftIndicator = state;
        }

        public void SetRightIndicator(bool state)
        {
            rightIndicator = state;
        }

        public void SetMissionInfo(string missionName, float progress, float timeRemaining)
        {
            if (missionNameText != null)
                missionNameText.text = missionName;

            if (missionProgressFill != null)
                missionProgressFill.fillAmount = Mathf.Clamp01(progress / 100f);

            if (missionTimerText != null)
            {
                int minutes = Mathf.FloorToInt(timeRemaining / 60f);
                int seconds = Mathf.FloorToInt(timeRemaining % 60f);
                missionTimerText.text = $"{minutes}:{seconds:00}";
            }
        }
    }
}