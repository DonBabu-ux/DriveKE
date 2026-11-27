using DRIVEKE.Settings;
using UnityEngine;
using UnityEngine.Audio;

namespace DRIVEKE.Audio
{
    /// <summary>
    /// Audio channel owner. Uses an AudioMixer when authored; otherwise creates functional procedural UI tones.
    /// Provides access via ServiceLocator for other systems.
    /// </summary>
    public sealed class AudioManager : MonoBehaviour
    {
        private AudioMixer _mixer;
        private AudioSource _uiSource;
        private AudioSource _ambientSource;
        private SettingsManager _settings;
        private AudioClip _confirmClip;
        private AudioClip _noticeClip;
        private AudioClip _hornClip;

        public bool IsInitialized { get; private set; }
        public string ChannelReport { get; private set; } = "Audio not initialized";

        // Singleton instance for easy access
        public static AudioManager Instance { get; private set; }

        public void Initialize(SettingsManager settings)
        {
            _settings = settings;
            _mixer = Resources.Load<AudioMixer>("Audio/Mixers/DRIVEKEMixer");

            GameObject audioObject = new GameObject("AudioManager");
            Instance = audioObject.AddComponent<AudioManager>();

            _uiSource = audioObject.AddComponent<AudioSource>();
            _uiSource.playOnAwake = false;
            _uiSource.spatialBlend = 0f;

            _ambientSource = audioObject.AddComponent<AudioSource>();
            _ambientSource.playOnAwake = false;
            _ambientSource.loop = true;
            _ambientSource.spatialBlend = 0f;

            if (_mixer != null)
            {
                AudioMixerGroup[] uiGroups = _mixer.FindMatchingGroups("UI");
                AudioMixerGroup[] envGroups = _mixer.FindMatchingGroups("Environment");
                if (uiGroups.Length > 0)
                {
                    _uiSource.outputAudioMixerGroup = uiGroups[0];
                }

                if (envGroups.Length > 0)
                {
                    _ambientSource.outputAudioMixerGroup = envGroups[0];
                }
            }

            _confirmClip = CreateToneClip("drke_ui_confirm", 660f, 0.12f, 0.18f);
            _noticeClip = CreateToneClip("drke_ui_notice", 440f, 0.09f, 0.12f);
            _hornClip = Resources.Load<AudioClip>("Audio/Clips/drke_horn") ?? CreateProceduralHornClip();

            ApplyVolumes();
            IsInitialized = true;
            ChannelReport = _mixer != null ? "Audio mixer connected" : "Procedural audio fallback active";
        }

        public void ApplyVolumes()
        {
            if (_settings == null) return;

            if (_mixer != null)
            {
                SetMixerParameter("MasterVolume", _settings.MasterVolume);
                SetMixerParameter("MusicVolume", _settings.MusicVolume);
                SetMixerParameter("SfxVolume", _settings.SfxVolume);
                SetMixerParameter("EngineVolume", _settings.EngineVolume);
            }
            else if (_uiSource != null)
            {
                _uiSource.volume = _settings.SfxVolume * _settings.MasterVolume;
                _ambientSource.volume = _settings.MusicVolume * _settings.MasterVolume;
            }
        }

        public void PlayConfirm()
        {
            if (_uiSource != null && _confirmClip != null)
            {
                _uiSource.PlayOneShot(_confirmClip);
            }
        }

        public void PlayNotice()
        {
            if (_uiSource != null && _noticeClip != null)
            {
                _uiSource.PlayOneShot(_noticeClip);
            }
        }

        public void PlayHorn()
        {
            if (_uiSource != null && _hornClip != null)
            {
                _uiSource.PlayOneShot(_hornClip);
            }
        }

        private void SetMixerParameter(string name, float linearVolume)
        {
            float db = linearVolume <= 0.0001f ? -80f : 20f * Mathf.Log10(linearVolume);
            _mixer.SetFloat(name, db);
        }

        private AudioClip CreateToneClip(string name, float frequency, float duration, float amplitude)
        {
            int sampleRate = 22050;
            int sampleCount = Mathf.Max(1, Mathf.FloorToInt(sampleRate * duration));
            float[] samples = new float[sampleCount];

            for (int i = 0; i < sampleCount; i++)
            {
                float t = i / (float)sampleRate;
                float envelope = 1f - (i / (float)sampleCount);
                samples[i] = Mathf.Sin(2f * Mathf.PI * frequency * t) * amplitude * envelope;
            }

            AudioClip clip = AudioClip.Create(name, sampleCount, 1, sampleRate, false);
            clip.SetData(samples, 0);
            return clip;
        }

        private AudioClip CreateProceduralHornClip()
        {
            // Create a simple honk sound - two tones with decay
            int sampleRate = 22050;
            int sampleCount = Mathf.Max(1, sampleRate * 1); // 1 second
            float[] samples = new float[sampleCount];

            for (int i = 0; i < sampleCount; i++)
            {
                float t = i / (float)sampleRate;
                // Double horn tone with different frequencies
                float tone1 = Mathf.Sin(2f * Mathf.PI * 330f * t) * 0.3f;
                float tone2 = Mathf.Sin(2f * Mathf.PI * 294f * t) * 0.3f;
                // Envelope: quick attack, slower decay
                float envelope = 1f - (i / (float)sampleCount);
                envelope = envelope * envelope; // square-envelope approximation
                samples[i] = (tone1 + tone2) * envelope * 0.2f;
            }

            AudioClip clip = AudioClip.Create("drke_horn", sampleCount, 1, sampleRate, false);
            clip.SetData(samples, 0);
            return clip;
        }
    }
}