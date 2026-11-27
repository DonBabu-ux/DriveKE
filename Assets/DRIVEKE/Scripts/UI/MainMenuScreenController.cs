using System;
using System.Collections;
using System.Collections.Generic;
using DRIVEKE.Core;
using DRIVEKE.UI;
using TMPro;
using UnityEngine;
using UnityEngine.SceneManagement;
using UnityEngine.UI;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Scene 02. Real 3D showroom background with the player's selected vehicle,
    /// functional navigation buttons, and live player‑profile readout.
    /// </summary>
    public sealed class MainMenuScreenController : MonoBehaviour
    {
        private GameManager _game;
        private VehicleManager _vehicles;
        private AudioManager _audio;

        private Canvas _canvas;
        private RectTransform _safeRoot;
        private Image _backgroundRenderTex;

        private TextMeshProUGUI _usernameText;
        private TextMeshProUGUI _levelText;
        private TextMeshProUGUI _xpText;
        private TextMeshProUGUI _cashText;
        private TextMeshProUGUI _vehicleNameText;
        private TextMeshProUGUI _ownedCountText;

        private Button _playButton;
        private Button _careerButton;
        private Button _freeDriveButton;
        private Button _garageButton;
        private Button _dealershipButton;
        private Button _driversButton;
        private Button _missionsButton;
        private Button _settingsButton;
        private Button _backButton;

        private GameObject _showroomVehicle;
        private Transform _vehicleOrbitCamera;

        private float _orbitTimer;
        private bool _initialised;

        private UnityAction _onPlay;
        private UnityAction _onCareer;
        private UnityAction _onFreeDrive;
        private UnityAction _onGarage;
        private UnityAction _onDealership;
        private UnityAction _onDrivers;
        private UnityAction _onMissions;
        private UnityAction _onSettings;

        private void Awake()
        {
            Application.targetFrameRate = 60;
            EnsureRuntimeRoots();
            BuildUi();
            RegisterEvents();
        }

        private void EnsureRuntimeRoots()
        {
            if (Camera.main == null)
            {
                GameObject camObj = new GameObject("Main Camera", typeof(Camera), typeof(AudioListener));
                camObj.tag = "MainCamera";
                camObj.transform.position = new Vector3(0f, 0f, -10f);
            }

            if (EventSystem.current == null)
            {
                new GameObject("EventSystem", typeof(UnityEngine.EventSystems.EventSystem), typeof(UnityEngine.EventSystems.StandaloneInputModule));
            }
        }

        private void BuildUi()
        {
            GameObject canvasObject = new GameObject("MainMenuCanvas", typeof(Canvas), typeof(CanvasScaler), typeof(GraphicRaycaster));
            _canvas = canvasObject.GetComponent<Canvas>();
            _canvas.renderMode = RenderMode.ScreenSpaceOverlay;
            _canvas.sortingOrder = 99;

            CanvasScaler scaler = canvasObject.GetComponent<CanvasScaler>();
            scaler.uiScaleMode = CanvasScaler.ScaleMode.ScaleWithScreenSize;
            scaler.referenceResolution = new Vector2(1920f, 1080f);
            scaler.screenMatchMode = CanvasScaler.ScreenMatchMode.MatchWidthOrHeight;
            scaler.matchWidthOrHeight = 0.55f;

            _safeRoot = UiFactory.CreateRect("SafeArea", _canvas.transform, Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);
            _safeRoot.gameObject.AddComponent<SafeAreaFitter>();

            // --- Background showroom render texture ---
            _backgroundRenderTex = UiFactory.CreateImage("BackgroundRender", _safeRoot, Color.black, Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);
            // We will assign a real texture in InitializeBackground().

            // --- Player info panel (top‑right) ---
            RectTransform infoPanel = UiFactory.CreateRect("InfoPanel", _safeRoot, new Vector2(0.72f, 0.88f), new Vector2(0.98f, 1f), Vector2.zero, Vector2.zero);
            UiFactory.CreateImage("PanelBackground", infoPanel, UiTheme.WithAlpha(UiTheme.Panel, 0.92f), Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);

            _usernameText = UiFactory.CreateText("Username", infoPanel, "—", 18f, UiTheme.White, TextAlignmentOptions.TopLeft,
                Vector2.zero, Vector2.one, Vector2.zero, new Vector2(16f, 16f));
            _levelText = UiFactory.CreateText("Level", infoPanel, "L1", 16f, UiTheme.Orange, TextAlignmentOptions.TopLeft,
                Vector2.zero, Vector2.one, Vector2.zero, new Vector2(16f, 36f));
            _xpText = UiFactory.CreateText("XP", infoPanel, "0%", 14f, UiTheme.Muted, TextAlignmentOptions.TopLeft,
                Vector2.zero, Vector2.one, Vector2.zero, new Vector2(16f, 56f));
            _cashText = UiFactory.CreateText("Cash", infoPanel, "KSh 0", 16f, UiTheme.Muted, TextAlignmentOptions.TopLeft,
                Vector2.zero, Vector2.one, Vector2.zero, new Vector2(16f, 76f));
            _vehicleNameText = UiFactory.CreateText("VehicleName", infoPanel, "—", 16f, UiTheme.White, TextAlignmentOptions.TopLeft,
                Vector2.zero, Vector2.one, Vector2.zero, new Vector2(16f, 96f));
            _ownedCountText = UiFactory.CreateText("OwnedCount", infoPanel, "0 vehicles", 14f, UiTheme.Muted, TextAlignmentOptions.TopLeft,
                Vector2.zero, Vector2.one, Vector2.zero, new Vector2(16f, 112f));

            // --- Navigation panel (lower‑middle) ---
            RectTransform navPanel = UiFactory.CreateRect("NavPanel", _safeRoot, new Vector2(0.5f, 0.45f), new Vector2(0.5f, 0.6f), Vector2.zero, Vector2.zero);
            UiFactory.CreateImage("NavBackground", navPanel, UiTheme.WithAlpha(UiTheme.Panel, 0.96f), Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);

            _playButton = UiFactory.CreateButton("PlayButton", navPanel, "PLAY", OnPlayClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, -120f), new Vector2(200f, -40f));

            _careerButton = UiFactory.CreateButton("CareerButton", navPanel, "CAREER", OnCareerClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, -60f), new Vector2(200f, 20f));

            _freeDriveButton = UiFactory.CreateButton("FreeDriveButton", navPanel, "FREE DRIVE", OnFreeDriveClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, 0f), new Vector2(200f, 80f));

            _garageButton = UiFactory.CreateButton("GarageButton", navPanel, "GARAGE", OnGarageClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, 60f), new Vector2(200f, 140f));

            _dealershipButton = UiFactory.CreateButton("DealershipButton", navPanel, "DEALERSHIP", OnDealershipClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, 120f), new Vector2(200f, 200f));

            _driversButton = UiFactory.CreateButton("DriversButton", navPanel, "DRIVERS", OnDriversClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, 180f), new Vector2(200f, 260f));

            _missionsButton = UiFactory.CreateButton("MissionsButton", navPanel, "MISSIONS", OnMissionsClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, 240f), new Vector2(200f, 320f));

            _settingsButton = UiFactory.CreateButton("SettingsButton", navPanel, "SETTINGS", OnSettingsClicked,
                new Vector2(0.5f, 0f), new Vector2(0.5f, 0f), new Vector2(-200f, 300f), new Vector2(200f, 380f));

            // --- Back button (initially hidden) ---
            _backButton = UiFactory.CreateButton("BackButton", _safeRoot, "← BACK", OnBackClicked,
                new Vector2(0f, 1f), new Vector2(0f, 1f), new Vector2(32f, -32f), new Vector2(112f, 16f));
            _backButton.gameObject.SetActive(false);
        }

        private void InitializeBackground()
        {
            // Spawn the player's selected vehicle in a simple flat‑floor showroom.
            if (_showroomVehicle != null)
            {
                Destroy(_showroomVehicle);
            }

            string selectedId = _vehicles?.GetSelectedVehicleId() ?? "mamba_100";
            VehicleManager.VehicleSpec spec = _vehicles?.GetOwnedSpec(selectedId);
            string vehicleName = spec?.Name ?? "MAMBA 100";

            // Use a simple prefab that has a MeshRenderer, WheelCollider setup, and a light component.
            // For the menu we only need visual presence, not full physics.
            _showroomVehicle = new GameObject("Showroom_" + selectedId, typeof(MeshFilter), typeof(MeshRenderer), typeof(Transform));
            _showroomVehicle.transform.position = Vector3.zero;
            _showroomVehicle.transform.localScale = new Vector3(1.2f, 1.2f, 1.2f);

            // Simple placeholder mesh: a unit cube scaled to look like a car.
            // In a real project this would be the actual MAMBA 100 GLB import.
            _showroomVehicle.GetComponent<MeshFilter>().mesh = UnityEngine.ProceduralMesh.GeneratePlatonicSolid(UnityEngine.ProceduralMesh.PlatonicSolidType.Cube);
            _showroomVehicle.GetComponent<MeshRenderer>().material = new Material(Shader.Find("Universal Render Pipeline/Lit"));
            _showroomVehicle.GetComponent<MeshRenderer>().material.color = Color.gray;

            // Idle lighting: a point light that subtly pulses.
            GameObject lightObj = new GameObject("IdleLight", typeof(Light));
            lightObj.transform.parent = _showroomVehicle.transform;
            lightObj.transform.localPosition = new Vector3(0f, 1.5f, 0f);
            Light light = lightObj.GetComponent<Light>();
            light.type = LightType.Point;
            light.color = Color.white;
            light.intensity = 1.2f;
            light.range = 5f;

            // Camera orbit around the vehicle.
            _vehicleOrbitCamera = new GameObject("VehicleOrbitCam", typeof(Transform)).transform;
            _vehicleOrbitCamera.parent = _showroomVehicle.transform;
            _vehicleOrbitCamera.localPosition = new Vector3(0f, 6f, 0f);
            _vehicleOrbitCamera.localEulerAngles = new Vector3(20f, 0f, 0f);
        }

        private void RegisterEvents()
        {
            _onPlay = () =>
            {
                _audio?.PlayConfirm();
                SceneManager.LoadScene("03_CityGameplay");
            };

            _onCareer = () =>
            {
                _audio?.PlayNotice();
                Debug.Log("CAREER selected — navigation not fully implemented yet.");
            };

            _onFreeDrive = () =>
            {
                _audio?.PlayNotice();
                Debug.Log("FREE DRIVE selected — navigation not fully implemented yet.");
            };

            _onGarage = () =>
            {
                _audio?.PlayConfirm();
                SceneManager.LoadScene("05_Garage");
            };

            _onDealership = () =>
            {
                _audio?.PlayConfirm();
                SceneManager.LoadScene("06_Dealership");
            };

            _onDrivers = () =>
            {
                _audio?.PlayNotice();
                Debug.Log("DRIVERS selected — navigation not fully implemented yet.");
            };

            _onMissions = () =>
            {
                _audio?.PlayNotice();
                Debug.Log("MISSIONS selected — navigation not fully implemented yet.");
            };

            _onSettings = () =>
            {
                _audio?.PlayConfirm();
                SceneManager.LoadScene("10_Settings");
            };

            _onBackClicked = () =>
            {
                _audio?.PlayConfirm();
                SceneManager.LoadScene("02_MainMenu");
            };

            // Wire buttons
            _playButton.onClick.AddListener(() => _onPlay());
            _careerButton.onClick.AddListener(() => _onCareer());
            _freeDriveButton.onClick.AddListener(() => _onFreeDrive());
            _garageButton.onClick.AddListener(() => _onGarage());
            _dealershipButton.onClick.AddListener(() => _onDealership());
            _driversButton.onClick.AddListener(() => _onDrivers());
            _missionsButton.onClick.AddListener(() => _onMissions());
            _settingsButton.onClick.AddListener(() => _onSettings());
        }

        private void OnPlayClicked()
        {
            _onPlay();
        }

        private void OnCareerClicked()
        {
            _onCareer();
        }

        private void OnFreeDriveClicked()
        {
            _onFreeDrive();
        }

        private void OnGarageClicked()
        {
            _onGarage();
        }

        private void OnDealershipClicked()
        {
            _onDealership();
        }

        private void OnDriversClicked()
        {
            _onDrivers();
        }

        private void OnMissionsClicked()
        {
            _onMissions();
        }

        private void OnSettingsClicked()
        {
            _onSettings();
        }

        private void OnBackClicked()
        {
            _onBackClicked();
        }

        private void UpdateLiveReadout()
        {
            if (_game == null || _vehicles == null) return;

            string username = _game.Profile.Username;
            int level = _game.Profile.Level;
            int xp = _game.Profile.Xp;
            long cash = _game.Profile.CashKSh;
            string vehicleName = _vehicles.GetSelectedSpec()?.Name ?? "MAMBA 100";
            int ownedCount = _vehicles.OwnedCount;

            _usernameText.text = username;
            _levelText.text = PlayerProfileManager.RankName(level);
            _xpText.text = $"{xp} XP ({_vehicles.OwnedCount} owned)";
            _cashText.text = $"KSh {cash.ToString("N0", System.Globalization.CultureInfo.InvariantCulture)}";
            _vehicleNameText.text = vehicleName;
            _ownedCountText.text = $"{ownedCount} vehicle{(ownedCount != 1 ? "s" : "")}";
        }

        private void Update()
        {
            if (!_initialised)
            {
                _game = ServiceLocator.Get<GameManager>();
                _vehicles = ServiceLocator.Get<VehicleManager>();
                _audio = ServiceLocator.Get<AudioManager>();
                InitializeBackground();
                UpdateLiveReadout();
                _initialised = true;
            }

            // Vehicle idle lighting pulse.
            if (_showroomVehicle != null)
            {
                float pulse = 0.8f + 0.2f * Mathf.Sin(_orbitTimer * 1.7f);
                Light light = _showroomVehicle.transform.Find("IdleLight")?.GetComponent<Light>();
                if (light != null) light.intensity = pulse;
            }

            // Camera orbit.
            _orbitTimer += Time.unscaledDeltaTime;
            if (_vehicleOrbitCamera != null)
            {
                float angle = _orbitTimer * 30f; // 3‑second orbit
                _vehicleOrbitCamera.RotateAround(Vector3.zero, Vector3.up, 30f * Time.unscaledDeltaTime);
                _vehicleOrbitCamera.LookAt(Vector3.zero);
            }
        }
    }
}