using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Missions
{
    /// <summary>
    /// Calculates mission scores based on performance metrics.
    /// </summary>
    public sealed class ScoringSystem : MonoBehaviour
    {
        [Header("Scoring Weights")]
        public float distanceWeight = 10f;
        public float timeWeight = 5f;
        public float violationPenalty = 500f;
        public float collisionPenalty = 300f;
        public float parkingAccuracyWeight = 2f;
        public float passengerComfortWeight = 1.5f;
        public float fuelEfficiencyWeight = 1f;
        public float smoothnessWeight = 0.5f;

        [Header("Star Thresholds")]
        public int oneStarScore = 1000;
        public int twoStarScore = 3000;
        public int threeStarScore = 5000;

        [Header("Reward Multipliers")]
        public float cashRewardMultiplier = 0.15f;
        public float xpRewardMultiplier = 0.04f;

        private int currentScore = 0;
        private int starRating = 0;
        private long cashReward = 0;
        private int xpReward = 0;

        public int GetScore() => currentScore;
        public int GetStarRating() => starRating;
        public long GetCashReward() => cashReward;
        public int GetXPReward() => xpReward;

        /// <summary>
        /// Calculate the score for a completed mission.
        /// </summary>
        public void CalculateScore(MissionManager mission, bool success)
        {
            if (!success)
            {
                currentScore = 0;
                starRating = 0;
                cashReward = 0;
                xpReward = 0;
                return;
            }

            // Base score from distance
            float score = mission.distanceTraveled * distanceWeight * 1000f;

            // Time bonus (faster = more points, up to a cap)
            float timeBonus = Mathf.Max(0f, (300f - mission.elapsedTime) * timeWeight);
            score += timeBonus;

            // Penalties
            score -= mission.violationCount * violationPenalty;
            score -= mission.collisionCount * collisionPenalty;

            // Parking accuracy bonus
            if (mission.hasParkingAccuracy)
            {
                score += mission.parkingAccuracy * parkingAccuracyWeight;
            }

            // Passenger comfort bonus
            if (mission.hasPassengerComfort)
            {
                score += mission.passengerComfort * passengerComfortWeight;
            }

            // Fuel efficiency bonus
            score += (100f - mission.fuelConsumed) * fuelEfficiencyWeight;

            // Driving smoothness bonus
            score += mission.drivingSmoothness * smoothnessWeight;

            currentScore = Mathf.Max(0, Mathf.RoundToInt(score));

            // Calculate star rating
            if (currentScore >= threeStarScore)
                starRating = 3;
            else if (currentScore >= twoStarScore)
                starRating = 2;
            else if (currentScore >= oneStarScore)
                starRating = 1;
            else
                starRating = 0;

            // Calculate rewards
            cashReward = Mathf.RoundToInt(currentScore * cashRewardMultiplier);
            xpReward = Mathf.RoundToInt(currentScore * xpRewardMultiplier);

            GameEvents.RaiseSystemNotice($"Mission scored: {currentScore} points, {starRating} stars");
        }

        /// <summary>
        /// Get a formatted score breakdown.
        /// </summary>
        public string GetScoreBreakdown(MissionManager mission)
        {
            return $"Distance: {mission.distanceTraveled:F1} km\n" +
                   $"Time: {mission.elapsedTime:F0}s\n" +
                   $"Violations: {mission.violationCount}\n" +
                   $"Collisions: {mission.collisionCount}\n" +
                   $"Parking: {mission.parkingAccuracy:F0}%\n" +
                   $"Comfort: {mission.passengerComfort:F0}%\n" +
                   $"Fuel: {mission.fuelConsumed:F1}L\n" +
                   $"Smoothness: {mission.drivingSmoothness:F0}%\n" +
                   $"Total Score: {currentScore}\n" +
                   $"Stars: {starRating}\n" +
                   $"Cash: KSh {cashReward}\n" +
                   $"XP: {xpReward}";
        }
    }
}