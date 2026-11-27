using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Missions
{
    /// <summary>
    /// ScriptableObject defining a mission's parameters.
    /// </summary>
    [CreateAssetMenu(fileName = "MissionDefinition", menuName = "DRIVE KE/Mission Definition")]
    public class MissionDefinition : ScriptableObject
    {
        [Header("Identity")]
        public string missionId;
        public string missionName;
        public string description;
        public MissionType missionType;

        [Header("Location")]
        public Vector3 startPosition;
        public Vector3 destinationPosition;
        public string sceneName = "03_CityGameplay";

        [Header("Objectives")]
        public float targetDistance = 0f;
        public float targetTime = 0f;
        public float targetSpeed = 0f;
        public int targetCollisions = 0;
        public int targetViolations = 0;

        [Header("Rewards")]
        public int baseScore = 1000;
        public long cashReward = 500;
        public int xpReward = 100;
        public int starThreshold1 = 1000;
        public int starThreshold2 = 3000;
        public int starThreshold3 = 5000;

        [Header("Unlock")]
        public int unlockLevel = 1;
        public string[] prerequisiteMissions;
        public bool isUnlocked = true;

        [Header("Passenger (for PassengerPickup)")]
        public GameObject passengerPrefab;
        public float passengerComfortDecay = 0.5f;

        [Header("Delivery (for Delivery)")]
        public GameObject packagePrefab;
        public float packageWeight = 5f;

        [Header("Emergency (for Emergency)")]
        public float timeLimit = 120f;
        public float penaltyPerCollision = 100f;

        [Header("Driving School (for DrivingSchool)")]
        public List<DrivingExerciseDefinition> exercises = new List<DrivingExerciseDefinition>();

        [Header("Highway (for Highway)")]
        public float maintainSpeed = 80f;
        public float maintainDuration = 30f;

        /// <summary>
        /// Get a formatted mission description.
        /// </summary>
        public string GetDescription()
        {
            string desc = description + "\n\n";

            switch (missionType)
            {
                case MissionType.ParkingTest:
                    desc += $"Park within {targetAccuracy:F1}m of target.";
                    break;
                case MissionType.PassengerPickup:
                    desc += $"Pick up passenger and deliver to destination.\nMaintain passenger comfort above {targetComfort}%.";
                    break;
                case MissionType.Delivery:
                    desc += $"Collect package and deliver within {targetTime:F0}s.\nAvoid excessive collisions.";
                    break;
                case MissionType.TrafficTest:
                    desc += $"Drive {targetDistance:F1} km.\nAvoid traffic violations and collisions.";
                    break;
                case MissionType.Highway:
                    desc += $"Maintain {maintainSpeed} km/h for {maintainDuration:F0}s.";
                    break;
                case MissionType.Emergency:
                    desc += $"Reach destination within {timeLimit:F0}s.\nPenalties for dangerous driving.";
                    break;
                case MissionType.DrivingSchool:
                    desc += $"Complete {exercises.Count} driving exercises.";
                    break;
                case MissionType.FreeDrive:
                    desc += "Explore the city freely.";
                    break;
            }

            return desc;
        }

        [Header("Mission Parameters")]
        public float targetAccuracy = 0.5f;
        public float targetComfort = 70f;
    }

    /// <summary>
    /// Driving exercise definition for Driving School missions.
    /// </summary>
    [System.Serializable]
    public class DrivingExerciseDefinition
    {
        public string id;
        public string name;
        public string description;
        public ExerciseType type;
        public float targetDistance;
        public float targetAngle;
        public float targetSpeed;
        public float targetAccuracy;
    }
}