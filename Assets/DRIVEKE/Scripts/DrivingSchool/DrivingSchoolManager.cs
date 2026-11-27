using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;
using DRIVEKE.Missions;
using DRIVEKE.Vehicle;

namespace DRIVEKE.DrivingSchool
{
    /// <summary>
    /// Manages the Driving School: lesson selection, exercise tracking,
    /// scoring, and progression.
    /// </summary>
    public sealed class DrivingSchoolManager : MonoBehaviour
    {
        [Header("Lesson Data")]
        public List<DrivingLesson> lessons = new List<DrivingLesson>();

        [Header("UI References")]
        public TextMeshProUGUI schoolTitle;
        public TextMeshProUGUI lessonNameText;
        public TextMeshProUGUI lessonDescriptionText;
        public TextMeshProUGUI exerciseInstructionText;
        public Slider exerciseProgressSlider;
        public TextMeshProUGUI scoreText;
        public TextMeshProUGUI starRatingText;
        public Transform lessonListContainer;
        public GameObject lessonListItemPrefab;

        [Header("Exercise Objects")]
        public GameObject conePrefab;
        public GameObject parkingBayPrefab;
        public GameObject trafficSignPrefab;
        public GameObject trafficLightPrefab;
        public Transform exerciseContainer;

        [Header("References")]
        public MissionManager missionManager;
        public VehiclePhysicsController vehiclePhysics;
        public CameraController cameraController;
        public AudioManager audioManager;
        public ProgressionManager progressionManager;
        public EconomyManager economyManager;

        private DrivingLesson currentLesson;
        private int currentExerciseIndex = 0;
        private bool isExerciseActive = false;
        private float exerciseStartTime;
        private int collisionCount = 0;
        private int violationCount = 0;

        private void Awake()
        {
            if (ServiceLocator.TryGet<MissionManager>(out var mm))
                missionManager = mm;
            if (ServiceLocator.TryGet<CameraController>(out var cc))
                cameraController = cc;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
            if (ServiceLocator.TryGet<ProgressionManager>(out var pm))
                progressionManager = pm;
            if (ServiceLocator.TryGet<EconomyManager>(out var em))
                economyManager = em;
        }

        private void Start()
        {
            // Initialize lessons if empty
            if (lessons.Count == 0)
            {
                InitializeDefaultLessons();
            }

            // Populate lesson list
            PopulateLessonList();

            // Load first unlocked lesson
            LoadFirstUnlockedLesson();
        }

        private void InitializeDefaultLessons()
        {
            lessons.Add(new DrivingLesson
            {
                id = "lesson_01",
                name = "Basic Controls",
                description = "Learn steering, acceleration, and braking.",
                difficulty = 1,
                isUnlocked = true,
                isCompleted = false,
                starRating = 0,
                exercises = new List<DrivingExercise>
                {
                    new DrivingExercise { id = "ex_01_01", name = "Steer Straight", description = "Drive straight for 50 meters without deviating.", type = ExerciseType.StraightLine, targetDistance = 50f },
                    new DrivingExercise { id = "ex_01_02", name = "Gentle Turn", description = "Make a smooth left turn around a cone.", type = ExerciseType.GentleTurn, targetAngle = 90f },
                    new DrivingExercise { id = "ex_01_03", name = "Brake Test", description = "Brake from 40 km/h to 0 within 15 meters.", type = ExerciseType.BrakeTest, targetSpeed = 40f, targetDistance = 15f }
                }
            });

            lessons.Add(new DrivingLesson
            {
                id = "lesson_02",
                name = "Parking Basics",
                description = "Learn to park in marked spaces.",
                difficulty = 2,
                isUnlocked = false,
                isCompleted = false,
                starRating = 0,
                exercises = new List<DrivingExercise>
                {
                    new DrivingExercise { id = "ex_02_01", name = "Forward Park", description = "Park forward into a marked bay.", type = ExerciseType.ForwardPark, targetAccuracy = 0.5f },
                    new DrivingExercise { id = "ex_02_02", name = "Reverse Park", description = "Reverse park into a marked bay.", type = ExerciseType.ReversePark, targetAccuracy = 0.5f },
                    new DrivingExercise { id = "ex_02_03", name = "Parallel Park", description = "Parallel park between two cones.", type = ExerciseType.ParallelPark, targetAccuracy = 0.3f }
                }
            });

            lessons.Add(new DrivingLesson
            {
                id = "lesson_03",
                name = "Traffic Signs",
                description = "Learn to obey traffic signs and signals.",
                difficulty = 2,
                isUnlocked = false,
                isCompleted = false,
                starRating = 0,
                exercises = new List<DrivingExercise>
                {
                    new DrivingExercise { id = "ex_03_01", name = "Stop Sign", description = "Come to a complete stop at the stop sign.", type = ExerciseType.StopSign, targetSpeed = 0f },
                    new DrivingExercise { id = "ex_03_02", name = "Yield Sign", description = "Yield to oncoming traffic at the junction.", type = ExerciseType.YieldSign },
                    new DrivingExercise { id = "ex_03_03", name = "Speed Limit", description = "Maintain speed below 30 km/h through the zone.", type = ExerciseType.SpeedLimit, targetSpeed = 30f }
                }
            });
        }

        private void PopulateLessonList()
        {
            if (lessonListContainer == null || lessonListItemPrefab == null) return;

            foreach (Transform child in lessonListContainer)
            {
                Destroy(child.gameObject);
            }

            foreach (var lesson in lessons)
            {
                GameObject item = Instantiate(lessonListItemPrefab, lessonListContainer);
                // Set up item (name, difficulty, status, stars)
                Debug.Log($"Added lesson: {lesson.name} (Difficulty: {lesson.difficulty})");
            }
        }

        private void LoadFirstUnlockedLesson()
        {
            foreach (var lesson in lessons)
            {
                if (lesson.isUnlocked)
                {
                    LoadLesson(lesson.id);
                    break;
                }
            }
        }

        /// <summary>
        /// Load a lesson by ID.
        /// </summary>
        public void LoadLesson(string lessonId)
        {
            currentLesson = lessons.Find(l => l.id == lessonId);
            if (currentLesson == null) return;

            currentExerciseIndex = 0;

            if (lessonNameText != null)
                lessonNameText.text = currentLesson.name;
            if (lessonDescriptionText != null)
                lessonDescriptionText.text = currentLesson.description;

            // Load first exercise
            LoadCurrentExercise();

            if (audioManager != null)
                audioManager.PlayNotice();
        }

        /// <summary>
        /// Load the current exercise.
        /// </summary>
        private void LoadCurrentExercise()
        {
            if (currentLesson == null || currentExerciseIndex >= currentLesson.exercises.Count) return;

            var exercise = currentLesson.exercises[currentExerciseIndex];

            if (exerciseInstructionText != null)
                exerciseInstructionText.text = exercise.description;

            // Spawn exercise objects (cones, parking bays, signs)
            SpawnExerciseObjects(exercise);

            // Reset stats
            collisionCount = 0;
            violationCount = 0;
            exerciseStartTime = Time.time;
            isExerciseActive = true;

            if (exerciseProgressSlider != null)
                exerciseProgressSlider.value = 0f;
        }

        private void SpawnExerciseObjects(DrivingExercise exercise)
        {
            // Clear previous exercise objects
            if (exerciseContainer != null)
            {
                foreach (Transform child in exerciseContainer)
                {
                    Destroy(child.gameObject);
                }
            }

            // Spawn objects based on exercise type
            switch (exercise.type)
            {
                case ExerciseType.StraightLine:
                    // Spawn cones in a line
                    SpawnConesInLine(exercise.targetDistance);
                    break;
                case ExerciseType.GentleTurn:
                    // Spawn a cone to turn around
                    SpawnSingleCone(Vector3.zero);
                    break;
                case ExerciseType.BrakeTest:
                    // Spawn start and end markers
                    SpawnBrakeMarkers(exercise.targetDistance);
                    break;
                case ExerciseType.ForwardPark:
                case ExerciseType.ReversePark:
                case ExerciseType.ParallelPark:
                    // Spawn parking bay
                    SpawnParkingBay(Vector3.zero);
                    break;
                case ExerciseType.StopSign:
                    // Spawn stop sign
                    SpawnTrafficSign(Vector3.zero, "Stop");
                    break;
                case ExerciseType.YieldSign:
                    // Spawn yield sign
                    SpawnTrafficSign(Vector3.zero, "Yield");
                    break;
                case ExerciseType.SpeedLimit:
                    // Spawn speed limit sign
                    SpawnTrafficSign(Vector3.zero, "SpeedLimit");
                    break;
            }
        }

        private void SpawnConesInLine(float distance)
        {
            if (conePrefab == null || exerciseContainer == null) return;

            int coneCount = Mathf.CeilToInt(distance / 5f);
            for (int i = 0; i < coneCount; i++)
            {
                Vector3 pos = new Vector3(0f, 0f, i * 5f);
                Instantiate(conePrefab, pos, Quaternion.identity, exerciseContainer);
            }
        }

        private void SpawnSingleCone(Vector3 position)
        {
            if (conePrefab == null || exerciseContainer == null) return;
            Instantiate(conePrefab, position, Quaternion.identity, exerciseContainer);
        }

        private void SpawnBrakeMarkers(float distance)
        {
            if (exerciseContainer == null) return;
            // Spawn start and end markers
            GameObject startMarker = GameObject.CreatePrimitive(PrimitiveType.Cube);
            startMarker.transform.position = Vector3.zero;
            startMarker.transform.localScale = new Vector3(2f, 0.1f, 2f);
            startMarker.transform.parent = exerciseContainer;

            GameObject endMarker = GameObject.CreatePrimitive(PrimitiveType.Cube);
            endMarker.transform.position = new Vector3(0f, 0f, distance);
            endMarker.transform.localScale = new Vector3(2f, 0.1f, 2f);
            endMarker.transform.parent = exerciseContainer;
        }

        private void SpawnParkingBay(Vector3 position)
        {
            if (parkingBayPrefab == null || exerciseContainer == null) return;
            Instantiate(parkingBayPrefab, position, Quaternion.identity, exerciseContainer);
        }

        private void SpawnTrafficSign(Vector3 position, string signType)
        {
            if (trafficSignPrefab == null || exerciseContainer == null) return;
            GameObject sign = Instantiate(trafficSignPrefab, position, Quaternion.identity, exerciseContainer);
            // Set sign type
            Debug.Log($"Spawned {signType} sign");
        }

        /// <summary>
        /// Complete the current exercise.
        /// </summary>
        public void CompleteExercise(bool success)
        {
            if (!isExerciseActive) return;

            isExerciseActive = false;

            // Calculate score
            float timeElapsed = Time.time - exerciseStartTime;
            int stars = CalculateStars(success, timeElapsed, collisionCount, violationCount);

            // Update lesson
            if (currentLesson != null && currentExerciseIndex < currentLesson.exercises.Count)
            {
                var exercise = currentLesson.exercises[currentExerciseIndex];
                exercise.isCompleted = success;
                exercise.stars = stars;
            }

            // Update UI
            if (scoreText != null)
                scoreText.text = $"Score: {stars * 1000}";
            if (starRatingText != null)
                starRatingText.text = new string('★', stars) + new string('☆', 3 - stars);

            // Play sound
            if (audioManager != null)
            {
                if (success)
                    audioManager.PlayConfirm();
                else
                    audioManager.PlayNotice();
            }

            // Check if lesson is complete
            CheckLessonComplete();

            GameEvents.RaiseSystemNotice(success ? "Exercise complete!" : "Exercise failed. Try again.");
        }

        private int CalculateStars(bool success, float timeElapsed, int collisions, int violations)
        {
            if (!success) return 0;

            int stars = 1; // base star for completion

            if (collisions == 0) stars++;
            if (violations == 0) stars++;

            return Mathf.Clamp(stars, 0, 3);
        }

        private void CheckLessonComplete()
        {
            if (currentLesson == null) return;

            bool allComplete = true;
            foreach (var ex in currentLesson.exercises)
            {
                if (!ex.isCompleted)
                {
                    allComplete = false;
                    break;
                }
            }

            if (allComplete)
            {
                currentLesson.isCompleted = true;

                // Calculate total stars
                int totalStars = 0;
                foreach (var ex in currentLesson.exercises)
                {
                    totalStars += ex.stars;
                }
                currentLesson.starRating = Mathf.Clamp(totalStars / currentLesson.exercises.Count, 0, 3);

                // Unlock next lesson
                int currentIndex = lessons.IndexOf(currentLesson);
                if (currentIndex >= 0 && currentIndex < lessons.Count - 1)
                {
                    lessons[currentIndex + 1].isUnlocked = true;
                }

                // Reward
                if (economyManager != null)
                {
                    long reward = 500 * currentLesson.starRating;
                    economyManager.Earn(reward, $"Driving school: {currentLesson.name}");
                }

                // XP
                if (progressionManager != null)
                {
                    progressionManager.GrantXp(200 * currentLesson.starRating, $"Driving school: {currentLesson.name}");
                }

                GameEvents.RaiseSystemNotice($"Lesson complete! {currentLesson.starRating} stars earned.");
            }
        }

        /// <summary>
        /// Move to the next exercise.
        /// </summary>
        public void NextExercise()
        {
            if (currentLesson == null) return;

            currentExerciseIndex++;
            if (currentExerciseIndex < currentLesson.exercises.Count)
            {
                LoadCurrentExercise();
            }
            else
            {
                // Lesson complete
                GameEvents.RaiseSystemNotice("All exercises complete!");
            }
        }

        /// <summary>
        /// Retry the current exercise.
        /// </summary>
        public void RetryExercise()
        {
            LoadCurrentExercise();
        }

        /// <summary>
        /// Show hint for current exercise.
        /// </summary>
        public void ShowHint()
        {
            if (currentLesson == null || currentExerciseIndex >= currentLesson.exercises.Count) return;

            var exercise = currentLesson.exercises[currentExerciseIndex];
            GameEvents.RaiseSystemNotice($"Hint: {exercise.description}");
        }

        private void Update()
        {
            if (!isExerciseActive) return;

            // Update progress
            if (exerciseProgressSlider != null && vehiclePhysics != null)
            {
                float progress = 0f;
                // Calculate progress based on exercise type
                // This is simplified - real implementation would track specific objectives
                exerciseProgressSlider.value = progress;
            }
        }

        // Collision tracking
        private void OnCollisionEnter(Collision collision)
        {
            if (isExerciseActive)
            {
                collisionCount++;
                GameEvents.RaiseSystemNotice($"Collision! ({collisionCount} total)");
            }
        }
    }

    /// <summary>
    /// Data structure for a driving lesson.
    /// </summary>
    [System.Serializable]
    public class DrivingLesson
    {
        public string id;
        public string name;
        public string description;
        public int difficulty;
        public bool isUnlocked;
        public bool isCompleted;
        public int starRating;
        public List<DrivingExercise> exercises = new List<DrivingExercise>();
    }

    /// <summary>
    /// Data structure for a driving exercise.
    /// </summary>
    [System.Serializable]
    public class DrivingExercise
    {
        public string id;
        public string name;
        public string description;
        public ExerciseType type;
        public float targetDistance;
        public float targetAngle;
        public float targetSpeed;
        public float targetAccuracy;
        public bool isCompleted;
        public int stars;
    }

    /// <summary>
    /// Types of driving exercises.
    /// </summary>
    public enum ExerciseType
    {
        StraightLine,
        GentleTurn,
        BrakeTest,
        ForwardPark,
        ReversePark,
        ParallelPark,
        StopSign,
        YieldSign,
        SpeedLimit,
        Slalom
    }
}