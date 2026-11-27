using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Audio;
using DRIVEKE.Core;
using DRIVEKE.Settings;

namespace DRIVEKE.Audio
{
    /// <summary>
    /// Full audio system: vehicle engines, environment, UI, music.
    /// Uses Audio Mixer for channel control.
    /// </summary>
    public sealed class AudioManager : MonoBehaviour
    {
        [Header("Audio Mixer")]
        public AudioMixer audioMixer;
        public AudioMixerGroup masterGroup;
        public AudioMixerGroup musicGroup;
        public AudioMixerGroup sfxGroup;
        public AudioMixerGroup engineGroup;
        public AudioMixerGroup environmentGroup;

        [Header("Vehicle Audio")]
        public AudioSource engineSource;
        public AudioClip engineIdleClip;
        public AudioClip engineRevClip;
        public float enginePitchMin = 0.5f;
        public float enginePitchMax = 2.0f;
        public float engineVolumeMin = 0.3f;
        public float engineVolumeMax = 1.0f;

        [Header("UI Audio")]
        public AudioSource uiSource;
        public AudioClip buttonClickClip;
        public AudioClip confirmClip;
        public AudioClip noticeClip;
        public AudioClip unlockClip;
        public AudioClip levelUpClip;
        public AudioClip missionCompleteClip;
        public AudioClip missionFailedClip;

        [Header("Environment Audio")]
        public AudioSource ambientSource;
        public AudioClip cityAmbienceClip;
        public AudioClip trafficAmbienceClip;
        public AudioClip birdsClip;
        public AudioClip windClip;
        public AudioSource rainSource;
        public AudioClip rainClip;
        public AudioClip thunderClip;

        [Header("Vehicle SFX")]
        public AudioSource sfxSource;
        public AudioClip hornClip;
        public AudioClip brakeClip;
        public AudioClip tireSquealClip;
        public AudioClip collisionClip;
        public AudioClip indicatorClickClip;
        public AudioClip gearShiftClip;

        [Header("Music")]
        public AudioSource musicSource;
        public AudioClip mainMenuMusic;
        public AudioClip garageMusic;
        public AudioClip gameplayMusic;
        public AudioClip missionResultsMusic;

        [Header("Settings")]
        public SettingsManager settings;

        // Singleton
        public static AudioManager Instance { get; private set; }

        private float currentEngineRPM = 0f;
        private float targetEngineRPM = 0f;
        private bool isEngineRunning = false;

        private void Awake()
        {
            if (Instance != null && Instance != this)
            {
                Destroy(gameObject);
                return;
            }
            Instance = this;
            DontDestroyOnLoad(gameObject);

            // Create audio sources if not assigned
            if (engineSource == null) engineSource = gameObject.AddComponent<AudioSource>();
            if (uiSource == null) uiSource = gameObject.AddComponent<AudioSource>();
            if (ambientSource == null) ambientSource = gameObject.AddComponent<AudioSource>();
            if (rainSource == null) rainSource = gameObject.AddComponent<AudioSource>();
            if (sfxSource == null) sfxSource = gameObject.AddComponent<AudioSource>();
            if (musicSource == null) musicSource = gameObject.AddComponent<AudioSource>();

            ConfigureAudioSources();
        }

        private void Start()
        {
            if (ServiceLocator.TryGet<SettingsManager>(out var sm))
                settings = sm;

            ApplyVolumes();
            PlayAmbient();
        }

        private void ConfigureAudioSources()
        {
            engineSource.loop = true;
            engineSource.playOnAwake = false;
            engineSource.spatialBlend = 0f;

            uiSource.loop = false;
            uiSource.playOnAwake = false;
            uiSource.spatialBlend = 0f;

            ambientSource.loop = true;
            ambientSource.playOnAwake = false;
            ambientSource.spatialBlend = 0f;

            rainSource.loop = true;
            rainSource.playOnAwake = false;
            rainSource.spatialBlend = 0f;

            sfxSource.loop = false;
            sfxSource.playOnAwake = false;
            sfxSource.spatialBlend = 0f;

            musicSource.loop = true;
            musicSource.playOnAwake = false;
            musicSource.spatialBlend = 0f;

            // Assign mixer groups
            if (masterGroup != null) engineSource.outputAudioMixerGroup = masterGroup;
            if (sfxGroup != null) uiSource.outputAudioMixerGroup = sfxGroup;
            if (environmentGroup != null) ambientSource.outputAudioMixerGroup = environmentGroup;
            if (environmentGroup != null) rainSource.outputAudioMixerGroup = environmentGroup;
            if (sfxGroup != null) sfxSource.outputAudioMixerGroup = sfxGroup;
            if (musicGroup != null) musicSource.outputAudioMixerGroup = musicGroup;
        }

        private void Update()
        {
            UpdateEngineSound();
        }

        // === VEHICLE AUDIO ===

        public void StartEngine()
        {
            isEngineRunning = true;
            if (engineSource != null && engineIdleClip != null)
            {
                engineSource.clip = engineIdleClip;
                engineSource.Play();
            }
        }

        public void StopEngine()
        {
            isEngineRunning = false;
            if (engineSource != null)
            {
                engineSource.Stop();
            }
        }

        public void UpdateEngineRPM(float rpm, float maxRpm)
        {
            targetEngineRPM = rpm;
            currentEngineRPM = Mathf.Lerp(currentEngineRPM, targetEngineRPM, 0.1f);

            if (engineSource != null && isEngineRunning)
            {
                float normalizedRPM = Mathf.Clamp01(currentEngineRPM / maxRpm);
                engineSource.pitch = Mathf.Lerp(enginePitchMin, enginePitchMax, normalizedRPM);
                engineSource.volume = Mathf.Lerp(engineVolumeMin, engineVolumeMax, normalizedRPM);
            }
        }

        public void PlayHorn()
        {
            if (sfxSource != null && hornClip != null)
            {
                sfxSource.PlayOneShot(hornClip);
            }
        }

        public void PlayBrake()
        {
            if (sfxSource != null && brakeClip != null)
            {
                sfxSource.PlayOneShot(brakeClip);
            }
        }

        public void PlayTireSqueal()
        {
            if (sfxSource != null && tireSquealClip != null)
            {
                sfxSource.PlayOneShot(tireSquealClip);
            }
        }

        public void PlayCollision()
        {
            if (sfxSource != null && collisionClip != null)
            {
                sfxSource.PlayOneShot(collisionClip);
            }
        }

        public void PlayIndicatorClick()
        {
            if (sfxSource != null && indicatorClickClip != null)
            {
                sfxSource.PlayOneShot(indicatorClickClip);
            }
        }

        public void PlayGearShift()
        {
            if (sfxSource != null && gearShiftClip != null)
            {
                sfxSource.PlayOneShot(gearShiftClip);
            }
        }

        private void UpdateEngineSound()
        {
            if (!isEngineRunning || engineSource == null) return;

            // Smooth pitch transition
            if (engineSource.isPlaying)
            {
                float targetPitch = Mathf.Lerp(enginePitchMin, enginePitchMax, currentEngineRPM / 6000f);
                engineSource.pitch = Mathf.Lerp(engineSource.pitch, targetPitch, 0.05f);
            }
        }

        // === UI AUDIO ===

        public void PlayButtonClick()
        {
            if (uiSource != null && buttonClickClip != null)
            {
                uiSource.PlayOneShot(buttonClickClip);
            }
        }

        public void PlayConfirm()
        {
            if (uiSource != null && confirmClip != null)
            {
                uiSource.PlayOneShot(confirmClip);
            }
        }

        public void PlayNotice()
        {
            if (uiSource != null && noticeClip != null)
            {
                uiSource.PlayOneShot(noticeClip);
            }
        }

        public void PlayUnlock()
        {
            if (uiSource != null && unlockClip != null)
            {
                uiSource.PlayOneShot(unlockClip);
            }
        }

        public void PlayLevelUp()
        {
            if (uiSource != null && levelUpClip != null)
            {
                uiSource.PlayOneShot(levelUpClip);
            }
        }

        public void PlayMissionComplete()
        {
            if (uiSource != null && missionCompleteClip != null)
            {
                uiSource.PlayOneShot(missionCompleteClip);
            }
        }

        public void PlayMissionFailed()
        {
            if (uiSource != null && missionFailedClip != null)
            {
                uiSource.PlayOneShot(missionFailedClip);
            }
        }

        // === ENVIRONMENT AUDIO ===

        public void PlayAmbient()
        {
            if (ambientSource != null && cityAmbienceClip != null)
            {
                ambientSource.clip = cityAmbienceClip;
                ambientSource.Play();
            }
        }

        public void PlayTrafficAmbience()
        {
            if (ambientSource != null && trafficAmbienceClip != null)
            {
                ambientSource.clip = trafficAmbienceClip;
                ambientSource.Play();
            }
        }

        public void PlayRain()
        {
            if (rainSource != null && rainClip != null)
            {
                rainSource.clip = rainClip;
                rainSource.Play();
            }
        }

        public void StopRain()
        {
            if (rainSource != null)
            {
                rainSource.Stop();
            }
        }

        public void PlayThunder()
        {
            if (sfxSource != null && thunderClip != null)
            {
                sfxSource.PlayOneShot(thunderClip);
            }
        }

        // === MUSIC ===

        public void PlayMainMenuMusic()
        {
            PlayMusic(mainMenuMusic);
        }

        public void PlayGarageMusic()
        {
            PlayMusic(garageMusic);
        }

        public void PlayGameplayMusic()
        {
            PlayMusic(gameplayMusic);
        }

        public void PlayMissionResultsMusic()
        {
            PlayMusic(missionResultsMusic);
        }

        public void StopMusic()
        {
            if (musicSource != null)
            {
                musicSource.Stop();
            }
        }

        private void PlayMusic(AudioClip clip)
        {
            if (musicSource != null && clip != null)
            {
                musicSource.clip = clip;
                musicSource.Play();
            }
        }

        // === VOLUME CONTROL ===

        public void ApplyVolumes()
        {
            if (settings == null) return;

            if (audioMixer != null)
            {
                SetMixerParameter("MasterVolume", settings.MasterVolume);
                SetMixerParameter("MusicVolume", settings.MusicVolume);
                SetMixerParameter("SfxVolume", settings.SfxVolume);
                SetMixerParameter("EngineVolume", settings.EngineVolume);
            }
            else
            {
                // Fallback: direct volume control
                if (engineSource != null)
                    engineSource.volume = settings.EngineVolume * settings.MasterVolume;
                if (uiSource != null)
                    uiSource.volume = settings.SfxVolume * settings.MasterVolume;
                if (ambientSource != null)
                    ambientSource.volume = settings.MusicVolume * settings.MasterVolume;
                if (rainSource != null)
                    rainSource.volume = settings.MusicVolume * settings.MasterVolume;
                if (sfxSource != null)
                    sfxSource.volume = settings.SfxVolume * settings.MasterVolume;
                if (musicSource != null)
                    musicSource.volume = settings.MusicVolume * settings.MasterVolume;
            }
        }

        private void SetMixerParameter(string name, float linearVolume)
        {
            float db = linearVolume <= 0.0001f ? -80f : 20f * Mathf.Log10(linearVolume);
            audioMixer.SetFloat(name, db);
        }

        public void SetMasterVolume(float volume)
        {
            if (settings != null)
            {
                settings.SetVolume("master", volume);
                ApplyVolumes();
            }
        }

        public void SetMusicVolume(float volume)
        {
            if (settings != null)
            {
                settings.SetVolume("music", volume);
                ApplyVolumes();
            }
        }

        public void SetSfxVolume(float volume)
        {
            if (settings != null)
            {
                settings.SetVolume("sfx", volume);
                ApplyVolumes();
            }
        }

        public void SetEngineVolume(float volume)
        {
            if (settings != null)
            {
                settings.SetVolume("engine", volume);
                ApplyVolumes();
            }
        }
    }
}