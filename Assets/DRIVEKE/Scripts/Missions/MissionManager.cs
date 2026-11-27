using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Save;

namespace DRIVEKE.Missions
{
    /// <summary>
    /// Manages missions: objectives, progress tracking, completion/failure.
    /// </summary>
    public sealed class MissionManager : MonoBehaviour
    {
        [Header("Current Mission")]
        public MissionData currentMission;
        public bool isMissionActive = false;

        [Header("Progress Tracking")]
        public float distanceTraveled = 0f;
        public float elapsedTime = 0f;
        public int collisionCount = 0;
        public int violationCount = 0;
        public float parkingAccuracy = 0f;
        public float passengerComfort = 100f;
        public float fuelConsumed = 0f;
        public float drivingSmoothness = 100f;

        [Header("Objectives")]
        public List<MissionObjective> objectives = new List<MissionObjective>();

        private ScoringSystem scoringSystem;
        private VehiclePhysicsController vehiclePhysics;
        private Vector3 startPosition;
        private float missionStartTime;

        public string CurrentMissionName => currentMission != null ? currentMission.name : "Free Drive";
        public bool HasNextMission() => false; // placeholder
        public void LoadNextMission() { } // placeholder

        private void Awake()
        {
            if (ServiceLocator.TryGet<ScoringSystem>(out var ss))
                scoringSystem = ss;
        }

        private void Start()
        {
            // Initialize with a default mission if none set
            if (currentMission == null)
            {
                currentMission = CreateDefaultMission();
            }
        }

        private void Update()
        {
            if (!isMissionActive) return;

            // Track elapsed time
            elapsedTime += Time.deltaTime;

            // Track distance
            if (vehiclePhysics != null)
            {
                // Approximate distance from speed
                distanceTraveled += vehiclePhysics.GetCurrentSpeedKmh() / 3600f * Time.deltaTime;
            }

            // Check objectives
            CheckObjectives();
        }

        /// <summary>
        /// Start a mission.
        /// </summary>
        public void StartMission(MissionData mission)
        {
            currentMission = mission;
            isMissionActive = true;
            distanceTraveled = 0f;
            elapsedTime = 0f;
            collisionCount = 0;
            violationCount = 0;
            parkingAccuracy = 0f;
            passengerComfort = 100f;
            fuelConsumed = 0f;
            drivingSmoothness = 100f;
            missionStartTime = Time.time;

            // Set up objectives
            SetupObjectives(mission);

            GameEvents.RaiseSystemNotice($"Mission started: {mission.name}");
        }

        /// <summary>
        /// End the mission (success or failure).
        /// </summary>
        public void EndMission(bool success)
        {
            isMissionActive = false;

            // Calculate final score
            if (scoringSystem != null)
            {
                scoringSystem.CalculateScore(this, success);
            }

            // Create result data
            MissionResultData result = new MissionResultData
            {
                missionName = currentMission != null ? currentMission.name : "Unknown",
                success = success,
                distance = distanceTraveled,
                time = elapsedTime,
                violations = violationCount,
                collisions = collisionCount,
                hasParkingAccuracy = currentMission != null && currentMission.type == MissionType.ParkingTest,
                parkingAccuracy = parkingAccuracy,
                hasPassengerComfort = currentMission != null && currentMission.type == MissionType.PassengerPickup,
                passengerComfort = passengerComfort,
                fuelConsumption = fuelConsumed,
                drivingSmoothness = drivingSmoothness,
                starRating = scoringSystem != null ? scoringSystem.GetStarRating() : 0,
                score = scoringSystem != null ? scoringSystem.GetScore() : 0,
                cashEarned = scoringSystem != null ? scoringSystem.GetCashReward() : 0,
                xpEarned = scoringSystem != null ? scoringSystem.GetXPReward() : 0,
                leveledUp = false,
                newLevelName = ""
            };

            MissionResultData.Current = result;

            // Process rewards
            if (success && ServiceLocator.TryGet<EconomyManager>(out var economy))
            {
                economy.Earn(result.cashEarned, $"Mission: {result.missionName}");
            }

            if (success && ServiceLocator.TryGet<ProgressionManager>(out var progression))
            {
                progression.GrantXp(result.xpEarned, $"Mission: {result.missionName}");
            }

            GameEvents.RaiseSystemNotice(success ? "Mission complete!" : "Mission failed.");
        }

        private void SetupObjectives(MissionData mission)
        {
            objectives.Clear();

            if (mission == null) return;

            switch (mission.type)
            {
                case MissionType.ParkingTest:
                    objectives.Add(new MissionObjective { type = ObjectiveType.ParkInSpace, target = 1, current = 0 });
                    break;
                case MissionType.PassengerPickup:
                    objectives.Add(new MissionObjective { type = ObjectiveType.ReachPickup, target = 1, current = 0 });
                    objectives.Add(new MissionObjective { type = ObjectiveType.ReachDestination, target = 1, current = 0 });
                    break;
                case MissionType.Delivery:
                    objectives.Add(new MissionObjective { type = ObjectiveType.CollectPackage, target = 1, current = 0 });
                    objectives.Add(new MissionObjective { type = ObjectiveType.ReachDestination, target = 1, current = 0 });
                    break;
                case MissionType.TrafficTest:
                    objectives.Add(new MissionObjective { type = ObjectiveType.DriveDistance, target = mission.targetDistance, current = 0 });
                    break;
                case MissionType.Highway:
                    objectives.Add(new MissionObjective { type = ObjectiveType.MaintainSpeed, target = mission.targetTime, current = 0 });
                    break;
                case MissionType.Emergency:
                    objectives.Add(new MissionObjective { type = ObjectiveType.ReachDestination, target = 1, current = 0 });
                    break;
                case MissionType.DrivingSchool:
                    // Handled by DrivingSchoolManager
                    break;
                case MissionType.FreeDrive:
                    // No objectives
                    break;
            }
        }

        private void CheckObjectives()
        {
            if (objectives.Count == 0) return;

            bool allComplete = true;
            foreach (var obj in objectives)
            {
                if (obj.current < obj.target)
                {
                    allComplete = false;
                    break;
                }
            }

            if (allComplete && isMissionActive)
            {
                EndMission(true);
            }
        }

        /// <summary>
        /// Record a collision.
        /// </summary>
        public void RecordCollision()
        {
            collisionCount++;
            GameEvents.RaiseSystemNotice($"Collision! ({collisionCount} total)");
        }

        /// <summary>
        /// Record a traffic violation.
        /// </summary>
        public void RecordViolation()
        {
            violationCount++;
            GameEvents.RaiseSystemNotice($"Traffic violation! ({violationCount} total)");
        }

        /// <summary>
        /// Update parking accuracy.
        /// </summary>
        public void UpdateParkingAccuracy(float accuracy)
        {
            parkingAccuracy = accuracy;
        }

        /// <summary>
        /// Update passenger comfort.
        /// </summary>
        public void UpdatePassengerComfort(float comfort)
        {
            passengerComfort = comfort;
        }

        /// <summary>
        /// Update fuel consumed.
        /// </summary>
        public void UpdateFuelConsumed(float fuel)
        {
            fuelConsumed = fuel;
        }

        /// <summary>
        /// Update driving smoothness.
        /// </summary>
        public void UpdateDrivingSmoothness(float smoothness)
        {
            drivingSmoothness = smoothness;
        }

        private MissionData CreateDefaultMission()
        {
            return new MissionData
            {
                id = "mission_default",
                name = "Free Drive",
                description = "Explore the city freely.",
                type = MissionType.FreeDrive,
                targetDistance = 0f,
                targetTime = 0f
            };
        }
    }

    /// <summary>
    /// Mission data structure.
    /// </summary>
    [System.Serializable]
    public class MissionData
    {
        public string id;
        public string name;
        public string description;
        public MissionType type;
        public float targetDistance;
        public float targetTime;
        public Vector3 startPosition;
        public Vector3 destinationPosition;
    }

    /// <summary>
    /// Mission types.
    /// </summary>
    public enum MissionType
    {
        ParkingTest,
        PassengerPickup,
        Delivery,
        TrafficTest,
        Highway,
        Emergency,
        DrivingSchool,
        FreeDrive
    }

    /// <summary>
    /// Mission objective structure.
    /// </summary>
    [System.Serializable]
    public class MissionObjective
    {
        public ObjectiveType type;
        public float target;
        public float current;
        public bool isComplete => current >= target;
    }

    /// <summary>
    /// Objective types.
    /// </summary>
    public enum ObjectiveType
    {
        ParkInSpace,
        ReachPickup,
        ReachDestination,
        CollectPackage,
        DriveDistance,
        MaintainSpeed,
        UseIndicators,
        StopAtSign
    }
}