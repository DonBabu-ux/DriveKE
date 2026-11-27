using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Vehicle;
using DRIVEKE.Economy;
using DRIVEKE.Save;

namespace DRIVEKE.Garage
{
    /// <summary>
    /// Manages the 3D garage: vehicle display, rotation, zoom, customization,
    /// performance upgrades, and repairs.
    /// </summary>
    public sealed class GarageManager : MonoBehaviour
    {
        [Header("Display")]
        public Transform displayPlatform;
        public Transform vehicleSpawnPoint;
        public Camera garageCamera;
        public float minZoom = 3f;
        public float maxZoom = 12f;
        public float rotationSpeed = 2f;
        public float zoomSpeed = 0.5f;

        [Header("References")]
        public VehicleManager vehicleManager;
        public CustomizationManager customizationManager;
        public PerformanceManager performanceManager;
        public DamageSystem damageSystem;
        public EconomyManager economyManager;
        public AudioManager audioManager;

        [Header("UI")]
        public TextMeshProUGUI vehicleNameText;
        public TextMeshProUGUI vehicleStatusText;
        public TextMeshProUGUI currencyText;

        private GameObject currentVehicleInstance;
        private string currentVehicleId;
        private float currentRotation = 0f;
        private float currentZoom = 8f;
        private bool isRotating = false;
        private Vector2 lastTouchPosition;

        private void Awake()
        {
            // Get references from ServiceLocator
            if (ServiceLocator.TryGet<VehicleManager>(out var vm))
                vehicleManager = vm;
            if (ServiceLocator.TryGet<CustomizationManager>(out var cm))
                customizationManager = cm;
            if (ServiceLocator.TryGet<PerformanceManager>(out var pm))
                performanceManager = pm;
            if (ServiceLocator.TryGet<DamageSystem>(out var ds))
                damageSystem = ds;
            if (ServiceLocator.TryGet<EconomyManager>(out var em))
                economyManager = em;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
        }

        private void Start()
        {
            // Load the currently selected vehicle
            if (vehicleManager != null)
            {
                string selectedId = vehicleManager.SelectedVehicleId;
                if (!string.IsNullOrEmpty(selectedId))
                {
                    LoadVehicle(selectedId);
                }
            }

            UpdateUI();
        }

        private void Update()
        {
            HandleInput();
            UpdateCamera();
        }

        private void HandleInput()
        {
            // Touch rotation
            if (Input.touchCount == 1)
            {
                Touch touch = Input.GetTouch(0);
                if (touch.phase == TouchPhase.Moved)
                {
                    float deltaX = touch.deltaPosition.x;
                    currentRotation += deltaX * rotationSpeed * 0.1f;
                    isRotating = true;
                }
                else if (touch.phase == TouchPhase.Ended)
                {
                    isRotating = false;
                }
            }
            else if (Input.touchCount == 2)
            {
                // Pinch to zoom
                Touch touch0 = Input.GetTouch(0);
                Touch touch1 = Input.GetTouch(1);

                Vector2 touch0PrevPos = touch0.position - touch0.deltaPosition;
                Vector2 touch1PrevPos = touch1.position - touch1.deltaPosition;

                float prevMagnitude = (touch0PrevPos - touch1PrevPos).magnitude;
                float currentMagnitude = (touch0.position - touch1.position).magnitude;

                float difference = currentMagnitude - prevMagnitude;
                currentZoom -= difference * zoomSpeed * 0.01f;
                currentZoom = Mathf.Clamp(currentZoom, minZoom, maxZoom);
            }
            else
            {
                // Mouse input for editor
                if (Input.GetMouseButton(0))
                {
                    float deltaX = Input.GetAxis("Mouse X");
                    currentRotation += deltaX * rotationSpeed;
                    isRotating = true;
                }
                else
                {
                    isRotating = false;
                }

                // Mouse wheel zoom
                float scroll = Input.GetAxis("Mouse ScrollWheel");
                if (scroll != 0f)
                {
                    currentZoom -= scroll * zoomSpeed * 5f;
                    currentZoom = Mathf.Clamp(currentZoom, minZoom, maxZoom);
                }
            }
        }

        private void UpdateCamera()
        {
            if (garageCamera == null || vehicleSpawnPoint == null) return;

            // Orbit camera around vehicle
            Vector3 offset = new Vector3(0f, 2f, -currentZoom);
            Quaternion rotation = Quaternion.Euler(15f, currentRotation, 0f);
            garageCamera.transform.position = vehicleSpawnPoint.position + rotation * offset;
            garageCamera.transform.LookAt(vehicleSpawnPoint.position + Vector3.up * 0.5f);
        }

        /// <summary>
        /// Load a vehicle into the garage display.
        /// </summary>
        public void LoadVehicle(string vehicleId)
        {
            if (string.IsNullOrEmpty(vehicleId)) return;

            // Destroy current vehicle
            if (currentVehicleInstance != null)
            {
                Destroy(currentVehicleInstance);
                currentVehicleInstance = null;
            }

            // Get vehicle spec
            VehicleSpec spec = VehicleManager.GetSpec(vehicleId);
            if (spec == null) return;

            // Load vehicle prefab
            // In a real project, this would load from Resources or Addressables
            GameObject prefab = Resources.Load<GameObject>($"Vehicles/{vehicleId}");
            if (prefab != null)
            {
                currentVehicleInstance = Instantiate(prefab, vehicleSpawnPoint);
                currentVehicleInstance.transform.localPosition = Vector3.zero;
                currentVehicleInstance.transform.localRotation = Quaternion.identity;
            }
            else
            {
                // Create placeholder
                currentVehicleInstance = GameObject.CreatePrimitive(PrimitiveType.Cube);
                currentVehicleInstance.transform.parent = vehicleSpawnPoint;
                currentVehicleInstance.transform.localPosition = Vector3.zero;
                currentVehicleInstance.transform.localScale = new Vector3(2f, 1f, 4f);
            }

            currentVehicleId = vehicleId;

            // Apply customization
            if (customizationManager != null)
            {
                customizationManager.ApplyCustomization(currentVehicleInstance, vehicleId);
            }

            UpdateUI();
        }

        /// <summary>
        /// Apply a paint color to the current vehicle.
        /// </summary>
        public void ApplyPaint(Color color)
        {
            if (currentVehicleInstance == null) return;

            if (customizationManager != null)
            {
                customizationManager.ApplyPaint(currentVehicleInstance, color);
            }

            if (audioManager != null)
                audioManager.PlayConfirm();
        }

        /// <summary>
        /// Upgrade a performance part.
        /// </summary>
        public void UpgradePerformance(string part, int level)
        {
            if (currentVehicleId == null) return;

            if (performanceManager != null)
            {
                bool success = performanceManager.UpgradePart(currentVehicleId, part, level);
                if (success && audioManager != null)
                    audioManager.PlayConfirm();
            }
        }

        /// <summary>
        /// Repair the current vehicle.
        /// </summary>
        public void RepairVehicle()
        {
            if (currentVehicleId == null) return;

            if (damageSystem != null)
            {
                float repairCost = damageSystem.CalculateRepairCost(currentVehicleId);
                if (economyManager != null && economyManager.Spend(repairCost, "Vehicle repair"))
                {
                    damageSystem.RepairVehicle(currentVehicleId);
                    if (audioManager != null)
                        audioManager.PlayConfirm();
                    UpdateUI();
                }
            }
        }

        /// <summary>
        /// Test headlights.
        /// </summary>
        public void TestHeadlights(bool on)
        {
            if (currentVehicleInstance == null) return;

            // Find headlight objects and toggle
            Transform[] lights = currentVehicleInstance.GetComponentsInChildren<Transform>();
            foreach (var light in lights)
            {
                if (light.name.Contains("Headlight"))
                {
                    light.gameObject.SetActive(on);
                }
            }
        }

        /// <summary>
        /// Test brake lights.
        /// </summary>
        public void TestBrakeLights(bool on)
        {
            if (currentVehicleInstance == null) return;

            Transform[] lights = currentVehicleInstance.GetComponentsInChildren<Transform>();
            foreach (var light in lights)
            {
                if (light.name.Contains("BrakeLight") || light.name.Contains("Taillight"))
                {
                    light.gameObject.SetActive(on);
                }
            }
        }

        /// <summary>
        /// Start engine (play sound, subtle vibration).
        /// </summary>
        public void StartEngine()
        {
            if (audioManager != null)
                audioManager.PlayEngineStart();

            // Subtle vibration (if supported)
            Handheld.Vibrate(50);
        }

        private void UpdateUI()
        {
            if (vehicleNameText != null && currentVehicleId != null)
            {
                VehicleSpec spec = VehicleManager.GetSpec(currentVehicleId);
                if (spec != null)
                    vehicleNameText.text = spec.Name;
            }

            if (vehicleStatusText != null && currentVehicleId != null)
            {
                // Show condition
                float condition = damageSystem != null ? damageSystem.GetCondition(currentVehicleId) : 100f;
                vehicleStatusText.text = $"Condition: {condition:F0}%";
            }

            if (currencyText != null && economyManager != null)
            {
                currencyText.text = $"KSh {economyManager.CashKSh.ToString("N0")}";
            }
        }
    }
}