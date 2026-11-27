using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;
using DRIVEKE.Drivers;

namespace DRIVEKE.Drivers
{
    /// <summary>
    /// Manages the Driver Selection screen: preview, selection, unlock.
    /// </summary>
    public sealed class DriverSelectionManager : MonoBehaviour
    {
        [Header("Display")]
        public Transform characterSpawnPoint;
        public Camera previewCamera;
        public float rotationSpeed = 2f;
        public float zoomSpeed = 0.5f;
        public float minZoom = 2f;
        public float maxZoom = 6f;

        [Header("UI References")]
        public TextMeshProUGUI screenTitle;
        public Transform driverListContainer;
        public GameObject driverListItemPrefab;
        public TextMeshProUGUI driverNameText;
        public TextMeshProUGUI driverGenderText;
        public TextMeshProUGUI driverSkinToneText;
        public TextMeshProUGUI driverHairStyleText;
        public TextMeshProUGUI driverOutfitText;
        public TextMeshProUGUI unlockStatusText;
        public TextMeshProUGUI unlockCostText;
        public Button selectButton;
        public Button unlockButton;
        public TextMeshProUGUI selectButtonText;
        public TextMeshProUGUI unlockButtonText;

        [Header("References")]
        public DriverManager driverManager;
        public EconomyManager economyManager;
        public AudioManager audioManager;
        public SceneManagerController sceneController;

        private GameObject currentCharacterInstance;
        private string selectedDriverId;
        private float currentRotation = 0f;
        private float currentZoom = 4f;

        private void Awake()
        {
            if (ServiceLocator.TryGet<DriverManager>(out var dm))
                driverManager = dm;
            if (ServiceLocator.TryGet<EconomyManager>(out var em))
                economyManager = em;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
            if (ServiceLocator.TryGet<SceneManagerController>(out var sc))
                sceneController = sc;
        }

        private void Start()
        {
            // Initialize default drivers if needed
            if (driverManager != null)
            {
                driverManager.InitializeDefaultDrivers();
            }

            // Populate driver list
            PopulateDriverList();

            // Select current driver
            if (driverManager != null)
            {
                selectedDriverId = driverManager.GetSelectedDriverId();
                if (!string.IsNullOrEmpty(selectedDriverId))
                {
                    SelectDriver(selectedDriverId);
                }
            }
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
            if (previewCamera == null || characterSpawnPoint == null) return;

            Vector3 offset = new Vector3(0f, 1.5f, -currentZoom);
            Quaternion rotation = Quaternion.Euler(10f, currentRotation, 0f);
            previewCamera.transform.position = characterSpawnPoint.position + rotation * offset;
            previewCamera.transform.LookAt(characterSpawnPoint.position + Vector3.up * 0.8f);
        }

        private void PopulateDriverList()
        {
            if (driverListContainer == null || driverListItemPrefab == null) return;

            // Clear existing items
            foreach (Transform child in driverListContainer)
            {
                Destroy(child.gameObject);
            }

            if (driverManager == null) return;

            var drivers = driverManager.GetAllDrivers();
            foreach (var driver in drivers)
            {
                GameObject item = Instantiate(driverListItemPrefab, driverListContainer);
                // Set up item (avatar, name, status)
                Debug.Log($"Added driver to list: {driver.name} (Unlocked: {driver.isUnlocked})");
            }
        }

        /// <summary>
        /// Select a driver to preview.
        /// </summary>
        public void SelectDriver(string driverId)
        {
            if (string.IsNullOrEmpty(driverId)) return;

            selectedDriverId = driverId;

            // Destroy current character
            if (currentCharacterInstance != null)
            {
                Destroy(currentCharacterInstance);
                currentCharacterInstance = null;
            }

            // Get driver definition
            var driver = driverManager != null ? driverManager.GetDriver(driverId) : null;
            if (driver == null) return;

            // Load character prefab
            if (driver.modelPrefab != null)
            {
                currentCharacterInstance = Instantiate(driver.modelPrefab, characterSpawnPoint);
                currentCharacterInstance.transform.localPosition = Vector3.zero;
                currentCharacterInstance.transform.localRotation = Quaternion.identity;
            }
            else
            {
                // Placeholder (capsule)
                currentCharacterInstance = GameObject.CreatePrimitive(PrimitiveType.Capsule);
                currentCharacterInstance.transform.parent = characterSpawnPoint;
                currentCharacterInstance.transform.localPosition = Vector3.zero;
                currentCharacterInstance.transform.localScale = new Vector3(0.5f, 1f, 0.5f);
            }

            UpdateUI(driver);
        }

        private void UpdateUI(DriverDefinition driver)
        {
            if (driver == null) return;

            if (driverNameText != null)
                driverNameText.text = driver.name;
            if (driverGenderText != null)
                driverGenderText.text = $"Gender: {driver.gender}";
            if (driverSkinToneText != null)
                driverSkinToneText.text = $"Skin: {driver.skinTone}";
            if (driverHairStyleText != null)
                driverHairStyleText.text = $"Hair: {driver.hairStyle}";
            if (driverOutfitText != null)
                driverOutfitText.text = $"Outfit: {driver.outfit}";

            bool isUnlocked = driver.isUnlocked;
            bool isSelected = selectedDriverId == driver.id;

            if (unlockStatusText != null)
                unlockStatusText.text = isUnlocked ? "✓ Unlocked" : "🔒 Locked";

            if (unlockCostText != null)
                unlockCostText.text = isUnlocked ? "" : $"Unlock: KSh {driver.unlockCost.ToString("N0")}";

            if (selectButton != null && selectButtonText != null)
            {
                selectButton.interactable = isUnlocked && !isSelected;
                selectButtonText.text = isSelected ? "SELECTED" : "SELECT";
            }

            if (unlockButton != null && unlockButtonText != null)
            {
                unlockButton.interactable = !isUnlocked;
                unlockButtonText.text = isUnlocked ? "UNLOCKED" : "UNLOCK";
                unlockButton.gameObject.SetActive(!isUnlocked);
            }
        }

        /// <summary>
        /// Select the current driver.
        /// </summary>
        public void OnSelectClicked()
        {
            if (driverManager == null || string.IsNullOrEmpty(selectedDriverId)) return;

            if (driverManager.SelectDriver(selectedDriverId))
            {
                if (audioManager != null)
                    audioManager.PlayConfirm();
                UpdateUI(driverManager.GetDriver(selectedDriverId));
            }
            else
            {
                if (audioManager != null)
                    audioManager.PlayNotice();
            }
        }

        /// <summary>
        /// Unlock the current driver.
        /// </summary>
        public void OnUnlockClicked()
        {
            if (driverManager == null || string.IsNullOrEmpty(selectedDriverId)) return;

            if (driverManager.UnlockDriver(selectedDriverId))
            {
                if (audioManager != null)
                    audioManager.PlayConfirm();
                UpdateUI(driverManager.GetDriver(selectedDriverId));
            }
            else
            {
                if (audioManager != null)
                    audioManager.PlayNotice();
            }
        }

        /// <summary>
        /// Go back to Main Menu.
        /// </summary>
        public void OnBackClicked()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            if (sceneController != null)
            {
                StartCoroutine(sceneController.LoadSceneRoutine("02_MainMenu", (success, msg) =>
                {
                    if (!success)
                        Debug.LogError("Failed to load Main Menu: " + msg);
                }));
            }
        }
    }
}