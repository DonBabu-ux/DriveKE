using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Missions
{
    /// <summary>
    /// Tracks mission objectives in real-time.
    /// </summary>
    public sealed class MissionObjectiveSystem : MonoBehaviour
    {
        [Header("Objectives")]
        public List<MissionObjective> objectives = new List<MissionObjective>();

        [Header("Progress")]
        public float overallProgress = 0f;
        public bool allObjectivesComplete = false;

        private MissionManager missionManager;

        private void Awake()
        {
            if (ServiceLocator.TryGet<MissionManager>(out var mm))
                missionManager = mm;
        }

        private void Update()
        {
            if (missionManager == null || !missionManager.isMissionActive) return;

            // Update objective progress
            UpdateObjectives();

            // Calculate overall progress
            CalculateOverallProgress();

            // Check if all complete
            CheckAllComplete();
        }

        private void UpdateObjectives()
        {
            foreach (var obj in objectives)
            {
                if (obj.isComplete) continue;

                switch (obj.type)
                {
                    case ObjectiveType.ParkInSpace:
                        // Check if vehicle is in parking space
                        // This would be updated by the parking detection system
                        break;
                    case ObjectiveType.ReachPickup:
                        // Check if player reached pickup location
                        break;
                    case ObjectiveType.ReachDestination:
                        // Check if player reached destination
                        break;
                    case ObjectiveType.CollectPackage:
                        // Check if package collected
                        break;
                    case ObjectiveType.DriveDistance:
                        // Update from mission manager
                        if (missionManager != null)
                            obj.current = missionManager.distanceTraveled;
                        break;
                    case ObjectiveType.MaintainSpeed:
                        // Check if speed maintained for duration
                        break;
                    case ObjectiveType.UseIndicators:
                        // Check if indicators used
                        break;
                    case ObjectiveType.StopAtSign:
                        // Check if stopped at sign
                        break;
                }
            }
        }

        private void CalculateOverallProgress()
        {
            if (objectives.Count == 0)
            {
                overallProgress = 1f;
                return;
            }

            float totalProgress = 0f;
            foreach (var obj in objectives)
            {
                float progress = obj.target > 0 ? obj.current / obj.target : 0f;
                totalProgress += Mathf.Clamp01(progress);
            }

            overallProgress = totalProgress / objectives.Count;
        }

        private void CheckAllComplete()
        {
            allObjectivesComplete = true;
            foreach (var obj in objectives)
            {
                if (!obj.isComplete)
                {
                    allObjectivesComplete = false;
                    break;
                }
            }

            if (allObjectivesComplete && missionManager != null && missionManager.isMissionActive)
            {
                missionManager.EndMission(true);
            }
        }

        /// <summary>
        /// Add a new objective.
        /// </summary>
        public void AddObjective(MissionObjective objective)
        {
            objectives.Add(objective);
        }

        /// <summary>
        /// Remove an objective.
        /// </summary>
        public void RemoveObjective(MissionObjective objective)
        {
            objectives.Remove(objective);
        }

        /// <summary>
        /// Clear all objectives.
        /// </summary>
        public void ClearObjectives()
        {
            objectives.Clear();
            overallProgress = 0f;
            allObjectivesComplete = false;
        }

        /// <summary>
        /// Get objective progress as percentage.
        /// </summary>
        public float GetObjectiveProgress(int index)
        {
            if (index < 0 || index >= objectives.Count) return 0f;
            var obj = objectives[index];
            return obj.target > 0 ? Mathf.Clamp01(obj.current / obj.target) : 0f;
        }

        /// <summary>
        /// Get overall progress as percentage.
        /// </summary>
        public float GetOverallProgressPercent()
        {
            return overallProgress * 100f;
        }
    }
}