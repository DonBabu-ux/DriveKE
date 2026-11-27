using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;
using DRIVEKE.Economy;
using DRIVEKE.Progress;
using DRIVEKE.Save;

namespace DRIVEKE.Missions
{
    /// <summary>
    /// Displays mission results: stats, rating, rewards, and action buttons.
    /// </summary>
    public sealed class MissionResultsController : MonoBehaviour
    {
        [Header("UI References")]
        public TextMeshProUGUI missionNameText;
        public TextMeshProUGUI completionStatusText;
        public TextMeshProUGUI starRatingText;
        public Image[] starImages;

        [Header("Stats")]
        public TextMeshProUGUI distanceText;
        public TextMeshProUGUI timeText;
        public TextMeshProUGUI violationsText;
        public TextMeshProUGUI collisionsText;
        public TextMeshProUGUI parkingAccuracyText;
        public TextMeshProUGUI passengerComfortText;
        public TextMeshProUGUI fuelConsumptionText;
        public TextMeshProUGUI drivingSmoothnessText;

        [Header("Rewards")]
        public TextMeshProUGUI scoreText;
        public TextMeshProUGUI cashEarnedText;
        public TextMeshProUGUI xpEarnedText;
        public TextMeshProUGUI levelUpText;

        [Header("Buttons")]
        public Button retryButton;
        public Button nextMissionButton;
        public Button continueButton;
        public Button garageButton;

        [Header("References")]
        public MissionManager missionManager;
        public ScoringSystem scoringSystem;
        public EconomyManager economyManager;
        public ProgressionManager progressionManager;
        public AudioManager audioManager;
        public SceneManagerController sceneController;

        [Header("Animation")]
        public float statRevealDelay = 0.1f;
        public float starRevealDelay = 0.2f;
        public float rewardCountDuration = 1.5f;

        private MissionResultData resultData;
        private bool isAnimating = false;

        private void Awake()
        {
            if (ServiceLocator.TryGet<MissionManager>(out var mm))
                missionManager = mm;
            if (ServiceLocator.TryGet<ScoringSystem>(out var ss))
                scoringSystem = ss;
            if (ServiceLocator.TryGet<EconomyManager>(out var em))
                economyManager = em;
            if (ServiceLocator.TryGet<ProgressionManager>(out var pm))
                progressionManager = pm;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
            if (ServiceLocator.TryGet<SceneManagerController>(out var sc))
                sceneController = sc;
        }

        private void Start()
        {
            // Get result data from MissionManager or a static holder
            resultData = MissionResultData.Current;

            if (resultData != null)
            {
                StartCoroutine(AnimateResults());
            }
            else
            {
                Debug.LogWarning("No mission result data found.");
            }

            // Wire buttons
            if (retryButton != null)
                retryButton.onClick.AddListener(OnRetryClicked);
            if (nextMissionButton != null)
                nextMissionButton.onClick.AddListener(OnNextMissionClicked);
            if (continueButton != null)
                continueButton.onClick.AddListener(OnContinueClicked);
            if (garageButton != null)
                garageButton.onClick.AddListener(OnGarageClicked);
        }

        private IEnumerator AnimateResults()
        {
            isAnimating = true;

            // Hide all stats initially
            HideAllStats();

            // 1. Fade in overlay (handled by canvas group)
            yield return new WaitForSeconds(0.3f);

            // 2. Show mission name and status
            if (missionNameText != null)
                missionNameText.text = resultData.missionName;
            if (completionStatusText != null)
            {
                completionStatusText.text = resultData.success ? "MISSION COMPLETE" : "MISSION FAILED";
                completionStatusText.color = resultData.success ? new Color(0.15f, 0.68f, 0.38f) : new Color(0.9f, 0.28f, 0.3f);
            }

            // Play sound
            if (audioManager != null)
            {
                if (resultData.success)
                    audioManager.PlayConfirm();
                else
                    audioManager.PlayNotice();
            }

            yield return new WaitForSeconds(0.3f);

            // 3. Reveal stats one by one
            yield return StartCoroutine(RevealStats());

            // 4. Reveal star rating
            yield return StartCoroutine(RevealStars());

            // 5. Count up rewards
            yield return StartCoroutine(CountUpRewards());

            // 6. Check for level up
            if (resultData.leveledUp)
            {
                yield return StartCoroutine(ShowLevelUp());
            }

            isAnimating = false;
        }

        private void HideAllStats()
        {
            if (distanceText != null) distanceText.gameObject.SetActive(false);
            if (timeText != null) timeText.gameObject.SetActive(false);
            if (violationsText != null) violationsText.gameObject.SetActive(false);
            if (collisionsText != null) collisionsText.gameObject.SetActive(false);
            if (parkingAccuracyText != null) parkingAccuracyText.gameObject.SetActive(false);
            if (passengerComfortText != null) passengerComfortText.gameObject.SetActive(false);
            if (fuelConsumptionText != null) fuelConsumptionText.gameObject.SetActive(false);
            if (drivingSmoothnessText != null) drivingSmoothnessText.gameObject.SetActive(false);
        }

        private IEnumerator RevealStats()
        {
            // Distance
            if (distanceText != null)
            {
                distanceText.gameObject.SetActive(true);
                distanceText.text = $"Distance: {resultData.distance:F1} km";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Time
            if (timeText != null)
            {
                timeText.gameObject.SetActive(true);
                int minutes = Mathf.FloorToInt(resultData.time / 60f);
                int seconds = Mathf.FloorToInt(resultData.time % 60f);
                timeText.text = $"Time: {minutes}:{seconds:00}";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Violations
            if (violationsText != null)
            {
                violationsText.gameObject.SetActive(true);
                violationsText.text = $"Traffic violations: {resultData.violations}";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Collisions
            if (collisionsText != null)
            {
                collisionsText.gameObject.SetActive(true);
                collisionsText.text = $"Collisions: {resultData.collisions}";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Parking accuracy (if applicable)
            if (parkingAccuracyText != null && resultData.hasParkingAccuracy)
            {
                parkingAccuracyText.gameObject.SetActive(true);
                parkingAccuracyText.text = $"Parking accuracy: {resultData.parkingAccuracy:F0}%";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Passenger comfort (if applicable)
            if (passengerComfortText != null && resultData.hasPassengerComfort)
            {
                passengerComfortText.gameObject.SetActive(true);
                passengerComfortText.text = $"Passenger comfort: {resultData.passengerComfort:F0}%";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Fuel consumption
            if (fuelConsumptionText != null)
            {
                fuelConsumptionText.gameObject.SetActive(true);
                fuelConsumptionText.text = $"Fuel consumption: {resultData.fuelConsumption:F1} L";
                yield return new WaitForSeconds(statRevealDelay);
            }

            // Driving smoothness
            if (drivingSmoothnessText != null)
            {
                drivingSmoothnessText.gameObject.SetActive(true);
                drivingSmoothnessText.text = $"Driving smoothness: {resultData.drivingSmoothness:F0}%";
                yield return new WaitForSeconds(statRevealDelay);
            }
        }

        private IEnumerator RevealStars()
        {
            int stars = resultData.starRating;

            for (int i = 0; i < starImages.Length; i++)
            {
                if (starImages[i] != null)
                {
                    starImages[i].gameObject.SetActive(true);
                    // Scale in with bounce
                    starImages[i].transform.localScale = Vector3.zero;
                    StartCoroutine(ScaleIn(starImages[i].transform, 0.3f));

                    // Set color based on earned
                    if (i < stars)
                    {
                        starImages[i].color = new Color(1f, 0.84f, 0f); // gold
                    }
                    else
                    {
                        starImages[i].color = new Color(0.54f, 0.58f, 0.65f); // gray
                    }
                }
                yield return new WaitForSeconds(starRevealDelay);
            }

            if (starRatingText != null)
            {
                starRatingText.text = $"{stars} star{(stars != 1 ? "s" : "")}";
            }
        }

        private IEnumerator ScaleIn(Transform target, float duration)
        {
            float elapsed = 0f;
            while (elapsed < duration)
            {
                elapsed += Time.unscaledDeltaTime;
                float t = elapsed / duration;
                // Bounce ease
                float scale = Mathf.Sin(t * Mathf.PI * 0.5f) * 1.2f;
                if (t > 0.8f)
                {
                    scale = Mathf.Lerp(1.2f, 1f, (t - 0.8f) / 0.2f);
                }
                target.localScale = Vector3.one * scale;
                yield return null;
            }
            target.localScale = Vector3.one;
        }

        private IEnumerator CountUpRewards()
        {
            float elapsed = 0f;
            int targetScore = resultData.score;
            long targetCash = resultData.cashEarned;
            int targetXP = resultData.xpEarned;

            while (elapsed < rewardCountDuration)
            {
                elapsed += Time.unscaledDeltaTime;
                float t = Mathf.Clamp01(elapsed / rewardCountDuration);
                // Ease out
                t = 1f - Mathf.Pow(1f - t, 3f);

                if (scoreText != null)
                    scoreText.text = $"Score: {Mathf.RoundToInt(targetScore * t).ToString("N0")}";
                if (cashEarnedText != null)
                    cashEarnedText.text = $"Cash: KSh {Mathf.RoundToInt(targetCash * t).ToString("N0")}";
                if (xpEarnedText != null)
                    xpEarnedText.text = $"XP: {Mathf.RoundToInt(targetXP * t).ToString("N0")}";

                yield return null;
            }

            // Final values
            if (scoreText != null)
                scoreText.text = $"Score: {targetScore.ToString("N0")}";
            if (cashEarnedText != null)
                cashEarnedText.text = $"Cash: KSh {targetCash.ToString("N0")}";
            if (xpEarnedText != null)
                xpEarnedText.text = $"XP: {targetXP.ToString("N0")}";
        }

        private IEnumerator ShowLevelUp()
        {
            if (levelUpText != null)
            {
                levelUpText.gameObject.SetActive(true);
                levelUpText.text = $"LEVEL UP! {resultData.newLevelName}";
                levelUpText.transform.localScale = Vector3.zero;
                StartCoroutine(ScaleIn(levelUpText.transform, 0.5f));

                if (audioManager != null)
                    audioManager.PlayConfirm();
            }

            yield return new WaitForSeconds(1f);
        }

        private void OnRetryClicked()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            if (sceneController != null)
            {
                StartCoroutine(sceneController.LoadSceneRoutine("03_CityGameplay", (success, msg) =>
                {
                    if (!success)
                        Debug.LogError("Failed to restart mission: " + msg);
                }));
            }
        }

        private void OnNextMissionClicked()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            // Load next mission if available
            if (missionManager != null && missionManager.HasNextMission())
            {
                missionManager.LoadNextMission();
                if (sceneController != null)
                {
                    StartCoroutine(sceneController.LoadSceneRoutine("03_CityGameplay", (success, msg) =>
                    {
                        if (!success)
                            Debug.LogError("Failed to load next mission: " + msg);
                    }));
                }
            }
            else
            {
                GameEvents.RaiseSystemNotice("No more missions available.");
            }
        }

        private void OnContinueClicked()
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

        private void OnGarageClicked()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            if (sceneController != null)
            {
                StartCoroutine(sceneController.LoadSceneRoutine("05_Garage", (success, msg) =>
                {
                    if (!success)
                        Debug.LogError("Failed to load Garage: " + msg);
                }));
            }
        }
    }

    /// <summary>
    /// Data structure for mission results.
    /// </summary>
    [System.Serializable]
    public class MissionResultData
    {
        public static MissionResultData Current;

        public string missionName;
        public bool success;
        public float distance;
        public float time;
        public int violations;
        public int collisions;
        public bool hasParkingAccuracy;
        public float parkingAccuracy;
        public bool hasPassengerComfort;
        public float passengerComfort;
        public float fuelConsumption;
        public float drivingSmoothness;
        public int starRating;
        public int score;
        public long cashEarned;
        public int xpEarned;
        public bool leveledUp;
        public string newLevelName;
    }
}