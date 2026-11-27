using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.AI;
using DRIVEKE.Core;

namespace DRIVEKE.Pedestrians
{
    /// <summary>
    /// Controls pedestrian AI: walking along sidewalks, waiting at crossings,
    /// crossing roads safely, following navigation paths.
    /// </summary>
    public sealed class PedestrianController : MonoBehaviour
    {
        [Header("Movement")]
        public float walkSpeed = 1.5f;
        public float runSpeed = 3f;
        public float rotationSpeed = 5f;
        public float stoppingDistance = 0.5f;

        [Header("Behavior")]
        public bool waitForCrossing = true;
        public float crossingWaitTime = 3f;
        public float lookAroundTime = 1f;

        [Header("References")]
        public NavMeshAgent navAgent;
        public Animator animator;
        public Transform[] waypoints;
        public LayerMask roadLayer;
        public LayerMask vehicleLayer;

        private int currentWaypoint = 0;
        private bool isWaiting = false;
        private bool isCrossing = false;
        private float waitTimer = 0f;
        private Vector3 targetPosition;

        private void Awake()
        {
            if (navAgent == null)
                navAgent = GetComponent<NavMeshAgent>();
            if (animator == null)
                animator = GetComponent<Animator>();

            if (navAgent != null)
            {
                navAgent.speed = walkSpeed;
                navAgent.stoppingDistance = stoppingDistance;
                navAgent.angularSpeed = rotationSpeed * 50f;
            }
        }

        private void Start()
        {
            if (waypoints != null && waypoints.Length > 0)
            {
                SetDestination(waypoints[0].position);
            }
        }

        private void Update()
        {
            if (navAgent == null) return;

            // Update animation
            UpdateAnimation();

            // Check if reached destination
            if (!navAgent.pathPending && navAgent.remainingDistance <= stoppingDistance)
            {
                OnReachedWaypoint();
            }

            // Handle waiting at crossing
            if (isWaiting)
            {
                HandleWaiting();
            }
        }

        private void UpdateAnimation()
        {
            if (animator == null) return;

            float speed = navAgent.velocity.magnitude;
            animator.SetFloat("Speed", speed);
            animator.SetBool("IsWalking", speed > 0.1f);
            animator.SetBool("IsWaiting", isWaiting);
        }

        private void OnReachedWaypoint()
        {
            if (isWaiting) return;

            // Move to next waypoint
            if (waypoints != null && waypoints.Length > 0)
            {
                currentWaypoint = (currentWaypoint + 1) % waypoints.Length;
                SetDestination(waypoints[currentWaypoint].position);
            }
        }

        private void SetDestination(Vector3 destination)
        {
            if (navAgent == null) return;

            // Check if destination is on a road (need to cross)
            if (waitForCrossing && IsOnRoad(destination))
            {
                // Wait before crossing
                isWaiting = true;
                waitTimer = crossingWaitTime;
                navAgent.isStopped = true;
            }
            else
            {
                navAgent.SetDestination(destination);
                navAgent.isStopped = false;
            }
        }

        private bool IsOnRoad(Vector3 position)
        {
            // Check if position is on a road surface
            RaycastHit hit;
            if (Physics.Raycast(position + Vector3.up * 1f, Vector3.down, out hit, 2f))
            {
                return hit.collider.gameObject.layer == LayerMask.NameToLayer("Road");
            }
            return false;
        }

        private void HandleWaiting()
        {
            waitTimer -= Time.deltaTime;

            if (waitTimer <= 0f)
            {
                // Check if safe to cross
                if (IsSafeToCross())
                {
                    isWaiting = false;
                    navAgent.isStopped = false;
                    if (waypoints != null && waypoints.Length > 0)
                    {
                        navAgent.SetDestination(waypoints[currentWaypoint].position);
                    }
                }
                else
                {
                    // Reset wait timer
                    waitTimer = crossingWaitTime;
                }
            }
        }

        private bool IsSafeToCross()
        {
            // Check for nearby vehicles
            Collider[] vehicles = Physics.OverlapSphere(transform.position, 10f, vehicleLayer);
            if (vehicles.Length > 0)
            {
                // Check if any vehicle is approaching
                foreach (var vehicle in vehicles)
                {
                    Vector3 toVehicle = vehicle.transform.position - transform.position;
                    float distance = toVehicle.magnitude;
                    if (distance < 5f)
                    {
                        return false; // Too close to a vehicle
                    }
                }
            }
            return true;
        }

        /// <summary>
        /// Stop the pedestrian (e.g., at a crossing).
        /// </summary>
        public void Stop()
        {
            if (navAgent != null)
            {
                navAgent.isStopped = true;
                navAgent.velocity = Vector3.zero;
            }
            isWaiting = true;
        }

        /// <summary>
        /// Resume walking.
        /// </summary>
        public void Resume()
        {
            if (navAgent != null)
            {
                navAgent.isStopped = false;
            }
            isWaiting = false;
        }

        /// <summary>
        /// Set a new destination.
        /// </summary>
        public void SetNewDestination(Vector3 destination)
        {
            SetDestination(destination);
        }

        private void OnDrawGizmosSelected()
        {
            // Draw waypoint path
            if (waypoints != null && waypoints.Length > 1)
            {
                Gizmos.color = Color.green;
                for (int i = 0; i < waypoints.Length - 1; i++)
                {
                    if (waypoints[i] != null && waypoints[i + 1] != null)
                    {
                        Gizmos.DrawLine(waypoints[i].position, waypoints[i + 1].position);
                    }
                }
            }
        }
    }
}