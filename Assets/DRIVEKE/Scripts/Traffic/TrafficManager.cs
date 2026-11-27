using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Traffic
{
    /// <summary>
    /// Manages traffic spawning, despawning, and pooling.
    /// </summary>
    public sealed class TrafficManager : MonoBehaviour
    {
        [Header("Traffic Settings")]
        public int maxTrafficVehicles = 20;
        public float spawnRadius = 100f;
        public float despawnDistance = 150f;
        public float spawnInterval = 2f;
        public float trafficDensity = 0.7f;

        [Header("Traffic Prefabs")]
        public GameObject[] trafficPrefabs;
        public Transform trafficContainer;

        [Header("References")]
        public Transform playerTransform;

        private List<GameObject> activeTraffic = new List<GameObject>();
        private Queue<GameObject> trafficPool = new Queue<GameObject>();
        private float spawnTimer = 0f;

        private void Awake()
        {
            if (ServiceLocator.TryGet<SettingsManager>(out var sm))
            {
                trafficDensity = sm.TrafficDensity;
            }
        }

        private void Start()
        {
            // Pre-populate pool
            for (int i = 0; i < maxTrafficVehicles; i++)
            {
                if (trafficPrefabs.Length > 0)
                {
                    GameObject prefab = trafficPrefabs[Random.Range(0, trafficPrefabs.Length)];
                    GameObject vehicle = Instantiate(prefab);
                    vehicle.SetActive(false);
                    vehicle.transform.parent = trafficContainer;
                    trafficPool.Enqueue(vehicle);
                }
            }
        }

        private void Update()
        {
            if (playerTransform == null) return;

            // Spawn timer
            spawnTimer += Time.deltaTime;
            if (spawnTimer >= spawnInterval && activeTraffic.Count < maxTrafficVehicles * trafficDensity)
            {
                spawnTimer = 0f;
                SpawnTraffic();
            }

            // Despawn far vehicles
            DespawnFarVehicles();

            // Update active traffic
            UpdateActiveTraffic();
        }

        private void SpawnTraffic()
        {
            if (trafficPool.Count == 0) return;

            // Get a vehicle from pool
            GameObject vehicle = trafficPool.Dequeue();
            if (vehicle == null) return;

            // Find a spawn position
            Vector3 spawnPos = GetSpawnPosition();
            if (spawnPos == Vector3.zero) return;

            // Activate and position
            vehicle.SetActive(true);
            vehicle.transform.position = spawnPos;
            vehicle.transform.rotation = Quaternion.Euler(0f, Random.Range(0f, 360f), 0f);

            // Add to active list
            activeTraffic.Add(vehicle);

            // Initialize AI controller
            TrafficAIController ai = vehicle.GetComponent<TrafficAIController>();
            if (ai != null)
            {
                ai.Respawn(spawnPos, vehicle.transform.rotation);
            }
        }

        private Vector3 GetSpawnPosition()
        {
            if (playerTransform == null) return Vector3.zero;

            // Spawn in a ring around the player
            float angle = Random.Range(0f, 360f) * Mathf.Deg2Rad;
            float distance = Random.Range(30f, spawnRadius);

            Vector3 spawnPos = playerTransform.position + new Vector3(
                Mathf.Cos(angle) * distance,
                0f,
                Mathf.Sin(angle) * distance);

            // Raycast down to find road surface
            RaycastHit hit;
            if (Physics.Raycast(spawnPos + Vector3.up * 10f, Vector3.down, out hit, 20f))
            {
                spawnPos.y = hit.point.y;
            }

            return spawnPos;
        }

        private void DespawnFarVehicles()
        {
            for (int i = activeTraffic.Count - 1; i >= 0; i--)
            {
                GameObject vehicle = activeTraffic[i];
                if (vehicle == null)
                {
                    activeTraffic.RemoveAt(i);
                    continue;
                }

                float distance = Vector3.Distance(vehicle.transform.position, playerTransform.position);
                if (distance > despawnDistance)
                {
                    // Despawn
                    TrafficAIController ai = vehicle.GetComponent<TrafficAIController>();
                    if (ai != null)
                    {
                        ai.Despawn();
                    }

                    vehicle.SetActive(false);
                    trafficPool.Enqueue(vehicle);
                    activeTraffic.RemoveAt(i);
                }
            }
        }

        private void UpdateActiveTraffic()
        {
            // Update traffic density based on settings
            if (ServiceLocator.TryGet<SettingsManager>(out var sm))
            {
                trafficDensity = sm.TrafficDensity;
            }
        }

        /// <summary>
        /// Get the number of active traffic vehicles.
        /// </summary>
        public int GetActiveTrafficCount()
        {
            return activeTraffic.Count;
        }

        /// <summary>
        /// Clear all traffic.
        /// </summary>
        public void ClearTraffic()
        {
            foreach (var vehicle in activeTraffic)
            {
                if (vehicle != null)
                {
                    vehicle.SetActive(false);
                    trafficPool.Enqueue(vehicle);
                }
            }
            activeTraffic.Clear();
        }

        /// <summary>
        /// Set traffic density.
        /// </summary>
        public void SetTrafficDensity(float density)
        {
            trafficDensity = Mathf.Clamp01(density);
        }
    }
}