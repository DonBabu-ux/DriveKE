using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;
using DRIVEKE.Vehicle;
using DRIVEKE.Garage;

namespace DRIVEKE.Dealership
{
    /// <summary>
    /// Manages the dealership: vehicle display, selection, purchase validation,
    /// and ownership status.
    /// </summary>
    public sealed class DealershipManager : MonoBehaviour
    {
        [Header("Display")]
        public Transform displayPlatform;
        public Transform vehicleSpawnPoint;
        public Camera dealershipCamera;
        public float minZoom = 3f;
        public float maxZoom = 12f;
        public float rotationSpeed = 2f;
        public float zoomSpeed = 0.5f;

        [Header("UI References")]
        public TextMeshProUGUI dealershipTitle;
        public TextMeshProUGUI currencyText;
        public Transform vehicleListContainer;
        public GameObject vehicleListItemPrefab;
        public TextMeshProUGUI selectedVehicleName;
        public TextMeshProUGUI selectedVehicleCategory;
        public TextMeshProUGUI selectedVehiclePrice;
        public TextMeshProUGUI selectedVehicleSpecs;
        public Button purchaseButton;
        public TextMeshProUGUI purchaseButtonText;
        public TextMeshProUGUI ownershipStatusText;

        [Header("Confirmation Dialog")]
        public GameObject confirmDialog;
        public TextMeshProUGUI confirmMessage;
        public Button confirmYes;
        public Button confirmNo;

        [Header("References")]
        public VehicleManager vehicleManager;
        public EconomyManager economyManager;
        public AudioManager audioManager;

        private GameObject currentVehicleInstance;
        private string selectedVehicleId;
        private float currentRotation = 0f;
        private float currentZoom = 8f;
        private System.Action pendingPurchaseAction;

        private void Awake()
        {
            if (ServiceLocator.TryGet<VehicleManager>(out var vm))
                vehicleManager = vm;
            if (ServiceLocator.TryGet<EconomyManager>(out var em))
                economyManager = em;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
        }

        private void Start()
        {
            // Populate vehicle list
            PopulateVehicleList();

            // Select first vehicle
            if (vehicleManager != null)
            {
                var catalog = VehicleManager.BuildCatalog();
                if (catalog.Count > 0)
                {
                    // Select first non-owned vehicle, or first vehicle
                    string firstId = null;
                    foreach (var kvp in catalog)
                    {
                        if (!vehicleManager.IsOwned(kvp.Key))
                        {
                            firstId = kvp.Key;
                            break;
                        }
                    }
                    if (firstId == null)
                        firstId = catalog.Keys.GetEnumerator().Current;

                    SelectVehicle(firstId);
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
            if (dealershipCamera == null || vehicleSpawnPoint == null) return;

            Vector3 offset = new Vector3(0f, 2f, -currentZoom);
            Quaternion rotation = Quaternion.Euler(15f, currentRotation, 0f);
            dealershipCamera.transform.position = vehicleSpawnPoint.position + rotation * offset;
            dealershipCamera.transform.LookAt(vehicleSpawnPoint.position + Vector3.up * 0.5f);
        }

        private void PopulateVehicleList()
        {
            if (vehicleListContainer == null || vehicleListItemPrefab == null) return;

            // Clear existing items
            foreach (Transform child in vehicleListContainer)
            {
                Destroy(child.gameObject);
            }

            var catalog = VehicleManager.BuildCatalog();
            foreach (var kvp in catalog)
            {
                GameObject item = Instantiate(vehicleListItemPrefab, vehicleListContainer);
                // Set up item (thumbnail, name, price, status)
                // This would be done with a proper UI setup
                Debug.Log($"Added vehicle to list: {kvp.Value.Name}");
            }
        }

        /// <summary>
        /// Select a vehicle to display.
        /// </summary>
        public void SelectVehicle(string vehicleId)
        {
            if (string.IsNullOrEmpty(vehicleId)) return;

            selectedVehicleId = vehicleId;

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
            GameObject prefab = Resources.Load<GameObject>($"Vehicles/{vehicleId}");
            if (prefab != null)
            {
                currentVehicleInstance = Instantiate(prefab, vehicleSpawnPoint);
                currentVehicleInstance.transform.localPosition = Vector3.zero;
                currentVehicleInstance.transform.localRotation = Quaternion.identity;
            }
            else
            {
                // Placeholder
                currentVehicleInstance = GameObject.CreatePrimitive(PrimitiveType.Cube);
                currentVehicleInstance.transform.parent = vehicleSpawnPoint;
                currentVehicleInstance.transform.localPosition = Vector3.zero;
                currentVehicleInstance.transform.localScale = new Vector3(2f, 1f, 4f);
            }

            UpdateUI();
        }

        /// <summary>
        /// Attempt to purchase the selected vehicle.
        /// </summary>
        public void PurchaseSelectedVehicle()
        {
            if (string.IsNullOrEmpty(selectedVehicleId)) return;

            if (vehicleManager == null) return;

            VehicleSpec spec = VehicleManager.GetSpec(selectedVehicleId);
            if (spec == null) return;

            // Check if already owned
            if (vehicleManager.IsOwned(selectedVehicleId))
            {
                if (audioManager != null)
                    audioManager.PlayNotice();
                return;
            }

            // Check if can afford
            if (!vehicleManager.CanPurchase(selectedVehicleId))
            {
                if (audioManager != null)
                    audioManager.PlayNotice();
                ShowConfirmDialog($"Insufficient funds. Need KSh {spec.PriceKSh.ToString("N0")}", null);
                return;
            }

            // Show confirmation
            ShowConfirmDialog($"Purchase {spec.Name} for KSh {spec.PriceKSh.ToString("N0")}?", () =>
            {
                if (vehicleManager.Purchase(selectedVehicleId))
                {
                    if (audioManager != null)
                        audioManager.PlayConfirm();
                    UpdateUI();
                    GameEvents.RaiseSystemNotice($"Purchased {spec.Name}!");
                }
                else
                {
                    if (audioManager != null)
                        audioManager.PlayNotice();
                }
            });
        }

        private void ShowConfirmDialog(string message, System.Action onConfirm)
        {
            if (confirmDialog != null)
            {
                confirmDialog.SetActive(true);
                if (confirmMessage != null)
                    confirmMessage.text = message;
                pendingPurchaseAction = onConfirm;

                if (onConfirm == null)
                {
                    // Just show message, no confirm button needed
                    if (confirmYes != null)
                        confirmYes.gameObject.SetActive(false);
                }
                else
                {
                    if (confirmYes != null)
                        confirmYes.gameObject.SetActive(true);
                }
            }
        }

        private void OnConfirmYes()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            if (confirmDialog != null)
                confirmDialog.SetActive(false);

            pendingPurchaseAction?.Invoke();
            pendingPurchaseAction = null;
        }

        private void OnConfirmNo()
        {
            if (audioManager != null)
                audioManager.PlayNotice();

            if (confirmDialog != null)
                confirmDialog.SetActive(false);

            pendingPurchaseAction = null;
        }

        private void UpdateUI()
        {
            if (selectedVehicleId == null) return;

            VehicleSpec spec = VehicleManager.GetSpec(selectedVehicleId);
            if (spec == null) return;

            if (selectedVehicleName != null)
                selectedVehicleName.text = spec.Name;
            if (selectedVehicleCategory != null)
                selectedVehicleCategory.text = spec.Category;
            if (selectedVehiclePrice != null)
                selectedVehiclePrice.text = $"KSh {spec.PriceKSh.ToString("N0")}";
            if (selectedVehicleSpecs != null)
                selectedVehicleSpecs.text = $"Max Speed: {spec.MaxSpeedKmh} km/h\n" +
                    $"Acceleration: {spec.Acceleration:F1}\n" +
                    $"Handling: {spec.Handling:F1}\n" +
                    $"Braking: {spec.Braking:F1}\n" +
                    $"Weight: {spec.MassKg} kg\n" +
                    $"Fuel Capacity: {spec.FuelCapacityLitres} L\n" +
                    $"Efficiency: {spec.FuelEfficiency:F1} km/L\n" +
                    $"Durability: {spec.Durability:F0}%";

            if (currencyText != null && economyManager != null)
                currencyText.text = $"KSh {economyManager.CashKSh.ToString("N0")}";

            // Update purchase button
            if (purchaseButton != null && purchaseButtonText != null)
            {
                bool isOwned = vehicleManager != null && vehicleManager.IsOwned(selectedVehicleId);
                bool canPurchase = vehicleManager != null && vehicleManager.CanPurchase(selectedVehicleId);

                if (isOwned)
                {
                    purchaseButton.interactable = false;
                    purchaseButtonText.text = "OWNED";
                    if (ownershipStatusText != null)
                        ownershipStatusText.text = "✓ Owned";
                }
                else if (canPurchase)
                {
                    purchaseButton.interactable = true;
                    purchaseButtonText.text = "PURCHASE";
                    if (ownershipStatusText != null)
                        ownershipStatusText.text = "Available";
                }
                else
                {
                    purchaseButton.interactable = false;
                    purchaseButtonText.text = "INSUFFICIENT FUNDS";
                    if (ownershipStatusText != null)
                        ownershipStatusText.text = "Not enough money";
                }
            }
        }

        private void OnEnable()
        {
            // Refresh UI when enabled
            UpdateUI();
        }
    }
}