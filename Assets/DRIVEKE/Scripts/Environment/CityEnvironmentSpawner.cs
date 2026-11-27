using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Environment
{
    /// <summary>
    /// Spawns a basic city road grid and a pool of AI traffic vehicles.
    /// Attach to an empty GameObject in the City Gameplay scene.
    /// </summary>
    public sealed class CityEnvironmentSpawner : MonoBehaviour
    {
        [Header("Road Settings")]
        public int roadSegmentsX = 10;
        public int roadSegmentsZ = 10;
        public float segmentLength = 20f;
        public float roadWidth = 8f;

        [Header("Traffic Settings")]
        public GameObject trafficCarPrefab;
        public int initialTrafficCount = 12;
        public float trafficSpawnRadius = 50f;

        [Header("References")]
        public GamePlayerVehicle playerVehicle;

        private List<GameObject> trafficPool = new List<GameObject>();
        private Transform roadContainer;

        private void Awake()
        {
            roadContainer = new GameObject("RoadContainer").transform;
            roadContainer.parent = transform;

            GenerateRoadGrid();
            SpawnInitialTraffic();
        }

        private void GenerateRoadGrid()
        {
            for (int x = 0; x < roadSegmentsX; x++)
            {
                for (int z = 0; z < roadSegmentsZ; z++)
                {
                    // Simple straight segment; real project would use splines/prefabs.
                    GameObject segment = GameObject.CreatePrimitive(PrimitiveType.Cube);
                    segment.transform.parent = roadContainer;
                    segment.transform.localPosition = new Vector3(
                        x * segmentLength - (roadSegmentsX * segmentLength) / 2f + segmentLength / 2f,
                        0f,
                        z * segmentLength - (roadSegmentsZ * segmentLength) / 2f + segmentLength / 2f);
                    segment.transform.localScale = new Vector3(roadWidth * 0.5f, 0.1f, segmentLength);
                    segment.GetComponent<Renderer>().material = new Material(Shader.Find("Universal Render Pipeline/Lit"));
                    segment.GetComponent<Renderer>().material.color = new Color32(44, 62, 80, 255); // asphalt gray

                    // Mark lanes: simple white line material offset
                    GameObject leftLine = GameObject.CreatePrimitive(PrimitiveType.Cube);
                    leftLine.transform.parent = roadContainer;
                    leftLine.transform.localPosition = new Vector3(segment.transform.localPosition.x - roadWidth / 4f, 0.05f, segment.transform.localPosition.z);
                    leftLine.transform.localScale = new Vector3(0.1f, 0.05f, segmentLength);
                    leftLine.GetComponent<Renderer>().material = new Material(Shader.Find("Universal Render Pipeline/Lit"));
                    leftLine.GetComponent<Renderer>().material.color = Color.white;

                    GameObject rightLine = Instantiate(leftLine);
                    rightLine.transform.localPosition = new Vector3(segment.transform.localPosition.x + roadWidth / 4f, 0.05f, segment.transform.localPosition.z);
                }
            }
        }

        private void SpawnInitialTraffic()
        {
            for (int i = 0; i < initialTrafficCount; i++)
            {
                Vector3 spawnPos = transform.position + new Vector3(
                    Random.Range(-trafficSpawnRadius, trafficSpawnRadius),
                    0f,
                    Random.Range(-trafficSpawnRadius, trafficSpawnRadius));

                GameObject traffic = Instantiate(trafficCarPrefab, spawnPos, Quaternion.identity);
                traffic.transform.parent = roadContainer;
                trafficPool.Add(traffic);
            }
        }

        // Called by PlayerVehicle when it respawns or restarts mission
        public void RefreshTraffic()
        {
            foreach (var go in trafficPool)
            {
                if (go != null)
                {
                    Destroy(go);
                }
            }
            trafficPool.Clear();
            SpawnInitialTraffic();
        }
    }
}