using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.AI;

namespace DRIVEKE.Traffic
{
    /// <summary>
    /// Controls AI traffic vehicles: lane following, traffic light obedience,
    /// safe distance, lane changing, and spawning/despawning.
    /// Attach to each AI traffic vehicle prefab.
    /// </summary>
    public sealed class TrafficAIController : MonoBehaviour
    {
        [Header("Lane Settings")]
        public int laneIndex = 0; // 0 = leftmost, increasing to the right
        public float laneWidth = 3.5f;
        public float targetSpeed = 40f; // km/h
        public float minSafeDistance = 10f;
        public float maxSafeDistance = 30f;

        [Header("Behavior")]
        public bool obeyTrafficLights = true;
        public bool changeLanes = true;
        public float laneChangeCooldown = 3f;
        public float reactionTime = 0.5f;

        [Header("References")]
        public Transform orientationMarker; // helps determine forward direction
        public LayerMask trafficLayers;
        public Collider ownCollider;

        private NavMeshAgent navAgent;
        private Rigidbody rb;
        private float timer = 0f;
        private float laneChangeTimer = 0f;
        private int lastLane = -1;
        private bool isWaitingAtLight = false;
        private TrafficLightController lastLight = null;

        private void Awake()
        {
            navAgent = GetComponent<NavMeshAgent>();
            rb = GetComponent<Rigidbody>();
            
            if (navAgent == null)
            {
                navAgent = gameObject.AddComponent<NavMeshAgent>();
            }

            navAgent.speed = targetSpeed * 0.277778f; // convert km/h to m/s
            navAgent.stoppingDistance = minSafeDistance;
            navAgent.angularSpeed = 120f;
            
            // Ensure the vehicle stays in its lane
            navAgent.updateRotation = false;
        }

        private void FixedUpdate()
        {
            timer += Time.fixedDeltaTime;
            HandleLaneChange();
            HandleTrafficLights();
            AdjustSpeed();
        }

        private void HandleLaneChange()
        {
            if (!changeLanes) return;
            if (timer < laneChangeTimer) return;

            // Check if we can change lane left or right
            int direction = 0;
            if (CanChangeLane(-1)) direction = -1; // left
            else if (CanChangeLane(1)) direction = 1; // right

            if (direction != 0)
            {
                // Perform lane change
                Vector3 newPosition = transform.position + Vector3.right * direction * laneWidth;
                transform.position = newPosition;
                lastLane = laneIndex + direction;
                laneChangeTimer = timer + laneChangeCooldown;
            }
            else
            {
                // No lane change possible, reset timer to try again later
                laneChangeTimer = timer + 2f;
            }
        }

        private bool CanChangeLane(int direction)
        {
            // Simple raycast to check if adjacent lane is clear
            Vector3 origin = transform.position + Vector3.up * 0.5f;
            Vector3 directionVec = Vector3.right * laneWidth * direction;
            Vector3 forwardDir = orientationMarker != null ? orientationMarker.forward : transform.forward;

            // Cast forward a bit to check if there's space to merge
            RaycastHit hit;
            if (Physics.BoxCast(origin, new Vector3(laneWidth * 0.5f, 0.5f, 1f), forwardDir, out hit, Quaternion.identity, 5f, trafficLayers))
            {
                // Something in front - check if we can still change lane
                if (hit.distance < minSafeDistance)
                {
                    return false;
                }
            }

            // Check the target lane position
            Vector3 targetPos = transform.position + directionVec;
            // Simple check: is the target position within road bounds and not colliding?
            Collider[] overlap = Physics.OverlapBox(targetPos + Vector3.up * 1f, new Vector3(laneWidth * 0.5f, 1f, 1f), Quaternion.identity, trafficLayers);
            if (overlap.Length > 0)
            {
                return false;
            }

            return true;
        }

        private void HandleTrafficLights()
        {
            // Simple traffic light detection - in a full implementation,
            // would use raycast or area detection
            if (!obeyTrafficLights) return;

            timer += Time.fixedDeltaTime;

            // Every few seconds, check for nearby traffic light
            if (timer > 2f)
            {
                timer = 0f;
                CheckNearbyTrafficLight();
            }
        }

        private void CheckNearbyTrafficLight()
        {
            // This is a placeholder - real implementation would detect traffic lights
            // and make the AI vehicle stop/go appropriately
            // For now, just maintain current behavior
        }

        private void AdjustSpeed()
        {
            // Maintain target speed but slow down if too close to vehicle ahead
            // Raycast forward to detect distance
            RaycastHit hit;
            Vector3 forwardDir = orientationMarker != null ? orientationMarker.forward : transform.forward;

            if (Physics.Raycast(transform.position + Vector3.up * 0.5f, forwardDir, out hit, 20f, trafficLayers))
            {
                float distance = hit.distance;
                
                if (distance < minSafeDistance)
                {
                    // Slow down significantly
                    targetSpeed = Mathf.Max(10f, targetSpeed - 5f * Time.fixedDeltaTime);
                }
                else if (distance > maxSafeDistance)
                {
                    // Speed up if clear
                    targetSpeed = Mathf.Min(60f, targetSpeed + 3f * Time.fixedDeltaTime);
                }
            }

            // Update NavMeshAgent speed
            navAgent.speed = targetSpeed * 0.277778f;
        }

        // Call this when the vehicle should despawn (moved far from player)
        public void Despawn()
        {
            navAgent.enabled = false;
            rb.isKinematic = true;
            // Could also just Destroy(gameObject) after a delay
            gameObject.SetActive(false);
        }

        // Call this when the vehicle should respawn
        public void Respawn(Vector3 position, Quaternion rotation)
        {
            transform.position = position;
            transform.rotation = rotation;
            navAgent.enabled = true;
            rb.isKinematic = false;
            targetSpeed = 40f; // reset to default
        }
    }
}