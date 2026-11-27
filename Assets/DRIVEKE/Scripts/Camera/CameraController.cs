using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Camera
{
    /// <summary>
    /// Provides five camera modes for the player vehicle:
    /// 1. Third-Person Chase
    /// 2. Close Chase
    /// 3. Front Camera
    /// 4. Cockpit Camera
    /// 5. First-Person Driver Camera
    /// Smooth transitions between modes, speed-sensitive FOV, and camera shake options.
    /// </summary>
    public sealed class CameraController : MonoBehaviour
    {
        [Header("Camera Modes")]
        public CameraMode currentMode = CameraMode.ThirdPersonChase;
        public enum CameraMode
        {
            ThirdPersonChase,
            CloseChase,
            FrontCamera,
            CockpitCamera,
            FirstPersonDriver
        }

        [Header("Third-Person Chase Settings")]
        public Transform targetTransform; // player vehicle center
        public Vector3 offset = new Vector3(0f, 5f, -8f);
        public float chaseDistance = 8f;
        public float minDistance = 5f;
        public float maxDistance = 15f;
        public float damping = 5f;
        public float speedBasedFOV = true;
        public float minFOV = 60f;
        public float maxFOV = 90f;

        [Header("Close Chase Settings")]
        public float closeDistance = 3f;

        [Header("Front Camera Settings")]
        public Vector3 frontOffset = new Vector3(5f, 0f, 0f);

        [Header("Cockpit Camera Settings")]
        public Transform cockpitOrigin; // vehicle's internal camera pivot
        public float cockpitFov = 70f;

        [Header("First-Person Driver Camera")]
        public Transform driverEyePosition; // inside vehicle
        public float fovFirstPerson = 60f;

        [Header("Transition Settings")]
        public float transitionDuration = 0.5f;
        public AnimationCurve transitionCurve = AnimationCurve.EaseInOut(0f, 0f, 1f, 1f);

        [Header("Settings")]
        public bool cameraShake = false;
        public float shake intensity = 0.1f;
        public float shake duration = 0.3f;

        private Camera mainCam;
        private Vector3 originalPosition;
        private Quaternion originalRotation;
        private float originalFOV;
        private float timer = 0f;
        private CameraMode targetMode = CameraMode.ThirdPersonChase;
        private bool isTransitioning = false;

        private void Awake()
        {
            mainCam = Camera.main;
            if (mainCam == null) mainCam = GetComponent<Camera>();
            originalPosition = mainCam.transform.position;
            originalRotation = mainCam.transform.rotation;
            originalFOV = mainCam.fieldOfView;
        }

        private void LateUpdate()
        {
            if (isTransitioning)
            {
                timer += Time.unscaledDeltaTime;
                float t = timer / transitionDuration;
                t = Mathf.Clamp01(t);
                t = Mathf.SmoothStep(0f, 1f, t);

                // Interpolate position/rotation/FOV based on target mode
                UpdateCamera(t);

                if (t >= 1f)
                {
                    isTransitioning = false;
                    timer = 0f;
                }
            }
            else
            {
                // Update immediately when not transitioning
                UpdateCamera(1f);
            }

            // Apply camera shake if enabled
            if (cameraShake && Random.value < 0.01f) // simple trigger
            {
                StartCoroutine(ApplyCameraShake());
            }
        }

        private void UpdateCamera(float t)
        {
            Vector3 desiredPos = Vector3.zero;
            Quaternion desiredRot = Quaternion.identity;
            float desiredFOV = originalFOV;

            switch (currentMode)
            {
                case CameraMode.ThirdPersonChase:
                    desiredPos = targetTransform.position + offset;
                    desiredPos.z = -Mathf.Clamp(desiredPos.z, -maxDistance, -minDistance);
                    desiredRot = Quaternion.LookRotation(targetTransform.position - desiredPos);
                    if (speedBasedFOV && targetTransform.GetComponent<Rigidbody>() != null)
                    {
                        float speed = targetTransform.GetComponent<Rigidbody>().velocity.magnitude;
                        desiredFOV = Mathf.Lerp(minFOV, maxFOV, Mathf.Clamp01(speed / 100f));
                    }
                    break;

                case CameraMode.CloseChase:
                    desiredPos = targetTransform.position + Vector3.back * closeDistance;
                    desiredRot = Quaternion.LookRotation(targetTransform.position - desiredPos);
                    break;

                case CameraMode.FrontCamera:
                    desiredPos = targetTransform.position + frontOffset;
                    desiredRot = Quaternion.LookRotation(targetTransform.position - desiredPos);
                    break;

                case CameraMode.CockpitCamera:
                    if (cockpitOrigin != null)
                    {
                        desiredPos = cockpitOrigin.position;
                        desiredRot = cockpitOrigin.rotation;
                    }
                    else
                    {
                        desiredPos = targetTransform.position + Vector3.up * 1f;
                        desiredRot = Quaternion.LookRotation(targetTransform.position - desiredPos);
                    }
                    if (speedBasedFOV)
                    {
                        desiredFOV = cockpitFov;
                    }
                    break;

                case CameraMode.FirstPersonDriver:
                    if (driverEyePosition != null)
                    {
                        desiredPos = driverEyePosition.position;
                        desiredRot = driverEyePosition.rotation;
                    }
                    else
                    {
                        desiredPos = targetTransform.position + Vector3.up * 1.5f;
                        desiredRot = Quaternion.LookRotation(-targetTransform.forward);
                    }
                    desiredFOV = fovFirstPerson;
                    break;
            }

            // Smoothly move camera
            mainCam.transform.position = Vector3.Lerp(mainCam.transform.position, desiredPos, t * damping);
            mainCam.transform.rotation = Quaternion.Slerp(mainCam.transform.rotation, desiredRot, t * damping);
            mainCam.fieldOfView = Mathf.Lerp(mainCam.fieldOfView, desiredFOV, t * damping);
        }

        /// <summary>
        /// Switch to a different camera mode with smooth transition.
        /// </summary>
        /// <param name="newMode">The camera mode to switch to.</param>
        public void SetMode(CameraMode newMode)
        {
            if (isTransitioning) return;

            targetMode = newMode;
            currentMode = newMode;
            isTransitioning = true;
            timer = 0f;
        }

        /// <summary>
        /// Cycle to the next camera mode.
        /// </summary>
        public void NextMode()
        {
            int nextIndex = (int)currentMode + 1;
            if (nextIndex >= System.Enum.GetNames(typeof(CameraMode)).Length)
            {
                nextIndex = 0;
            }
            SetMode((CameraMode)nextIndex);
        }

        /// <summary>
        /// Apply a simple camera shake effect.
        /// </summary>
        private IEnumerator ApplyCameraShake()
        {
            float elapsed = 0f;

            Vector3 originalPos = mainCam.transform.position;
            Quaternion originalRot = mainCam.transform.rotation;

            while (elapsed < shake duration)
            {
                elapsed += Time.unscaledDeltaTime;
                float x = Random.Range(-1f, 1f) * shake intensity;
                float y = Random.Range(-1f, 1f) * shake intensity;
                mainCam.transform.position = originalPos + new Vector3(x, y, 0f);
                mainCam.transform.rotation = Quaternion.Euler(originalRot.eulerAngles + new Vector3(x, y, 0f));
                yield return null;
            }

            mainCam.transform.position = originalPos;
            mainCam.transform.rotation = originalRot;
        }
    }
}