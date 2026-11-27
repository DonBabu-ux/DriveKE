using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Manages UI screens, transitions, and overlay state.
    /// </summary>
    public sealed class UIManager : MonoBehaviour
    {
        [Header("Screen References")]
        public GameObject bootScreen;
        public GameObject mainMenuScreen;
        public GameObject cityGameplayScreen;
        public GameObject pauseMenuScreen;
        public GameObject garageScreen;
        public GameObject dealershipScreen;
        public GameObject drivingSchoolScreen;
        public GameObject missionResultsScreen;
        public GameObject driverSelectionScreen;
        public GameObject settingsScreen;

        [Header("Transition Settings")]
        public float fadeDuration = 0.3f;
        public CanvasGroup fadeCanvasGroup;

        [Header("State")]
        public UIScreen currentScreen = UIScreen.Boot;
        public bool isTransitioning = false;

        public enum UIScreen
        {
            Boot,
            MainMenu,
            CityGameplay,
            PauseMenu,
            Garage,
            Dealership,
            DrivingSchool,
            MissionResults,
            DriverSelection,
            Settings
        }

        private Dictionary<UIScreen, GameObject> screenMap;

        private void Awake()
        {
            // Build screen map
            screenMap = new Dictionary<UIScreen, GameObject>
            {
                { UIScreen.Boot, bootScreen },
                { UIScreen.MainMenu, mainMenuScreen },
                { UIScreen.CityGameplay, cityGameplayScreen },
                { UIScreen.PauseMenu, pauseMenuScreen },
                { UIScreen.Garage, garageScreen },
                { UIScreen.Dealership, dealershipScreen },
                { UIScreen.DrivingSchool, drivingSchoolScreen },
                { UIScreen.MissionResults, missionResultsScreen },
                { UIScreen.DriverSelection, driverSelectionScreen },
                { UIScreen.Settings, settingsScreen }
            };

            // Hide all screens except boot
            foreach (var kvp in screenMap)
            {
                if (kvp.Value != null && kvp.Key != UIScreen.Boot)
                {
                    kvp.Value.SetActive(false);
                }
            }
        }

        private void Start()
        {
            // Register with ServiceLocator
            if (!ServiceLocator.TryGet<UIManager>(out _))
            {
                ServiceLocator.Register(this);
            }
        }

        /// <summary>
        /// Show a screen with fade transition.
        /// </summary>
        public void ShowScreen(UIScreen screen)
        {
            if (isTransitioning) return;
            StartCoroutine(TransitionToScreen(screen));
        }

        /// <summary>
        /// Show a screen immediately without transition.
        /// </summary>
        public void ShowScreenImmediate(UIScreen screen)
        {
            if (isTransitioning) return;

            // Hide current screen
            if (screenMap.TryGetValue(currentScreen, out var currentObj) && currentObj != null)
            {
                currentObj.SetActive(false);
            }

            // Show new screen
            if (screenMap.TryGetValue(screen, out var newObj) && newObj != null)
            {
                newObj.SetActive(true);
            }

            currentScreen = screen;
        }

        /// <summary>
        /// Hide the current screen.
        /// </summary>
        public void HideCurrentScreen()
        {
            if (screenMap.TryGetValue(currentScreen, out var obj) && obj != null)
            {
                obj.SetActive(false);
            }
        }

        /// <summary>
        /// Get the current screen.
        /// </summary>
        public UIScreen GetCurrentScreen()
        {
            return currentScreen;
        }

        /// <summary>
        /// Check if a screen is visible.
        /// </summary>
        public bool IsScreenVisible(UIScreen screen)
        {
            if (screenMap.TryGetValue(screen, out var obj) && obj != null)
            {
                return obj.activeSelf;
            }
            return false;
        }

        private IEnumerator TransitionToScreen(UIScreen screen)
        {
            isTransitioning = true;

            // Fade out
            if (fadeCanvasGroup != null)
            {
                float elapsed = 0f;
                while (elapsed < fadeDuration)
                {
                    elapsed += Time.unscaledDeltaTime;
                    fadeCanvasGroup.alpha = 1f - (elapsed / fadeDuration);
                    yield return null;
                }
                fadeCanvasGroup.alpha = 0f;
            }

            // Switch screens
            if (screenMap.TryGetValue(currentScreen, out var currentObj) && currentObj != null)
            {
                currentObj.SetActive(false);
            }

            if (screenMap.TryGetValue(screen, out var newObj) && newObj != null)
            {
                newObj.SetActive(true);
            }

            currentScreen = screen;

            // Fade in
            if (fadeCanvasGroup != null)
            {
                float elapsed = 0f;
                while (elapsed < fadeDuration)
                {
                    elapsed += Time.unscaledDeltaTime;
                    fadeCanvasGroup.alpha = elapsed / fadeDuration;
                    yield return null;
                }
                fadeCanvasGroup.alpha = 1f;
            }

            isTransitioning = false;
        }

        /// <summary>
        /// Show a toast message.
        /// </summary>
        public void ShowToast(string message, float duration = 2f)
        {
            StartCoroutine(ShowToastCoroutine(message, duration));
        }

        private IEnumerator ShowToastCoroutine(string message, float duration)
        {
            // Create toast UI element
            // In a real implementation, this would use a prefab
            Debug.Log($"Toast: {message}");

            yield return new WaitForSeconds(duration);
        }

        /// <summary>
        /// Show a confirmation dialog.
        /// </summary>
        public void ShowConfirmDialog(string message, System.Action onConfirm, System.Action onCancel = null)
        {
            // In a real implementation, this would show a dialog prefab
            Debug.Log($"Confirm: {message}");
        }
    }
}