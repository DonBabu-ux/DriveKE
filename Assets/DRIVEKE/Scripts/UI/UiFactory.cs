using TMPro;
using UnityEngine;
using UnityEngine.Events;
using UnityEngine.UI;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Shared construction helpers. Every screen builds its own Canvas from these primitives; no flattened UI screenshots.
    /// </summary>
    public static class UiFactory
    {
        public static RectTransform CreateRect(string name, Transform parent, Vector2 anchorMin, Vector2 anchorMax, Vector2 offsetMin, Vector2 offsetMax)
        {
            GameObject go = new GameObject(name, typeof(RectTransform));
            go.transform.SetParent(parent, false);
            RectTransform rect = go.GetComponent<RectTransform>();
            rect.anchorMin = anchorMin;
            rect.anchorMax = anchorMax;
            rect.offsetMin = offsetMin;
            rect.offsetMax = offsetMax;
            return rect;
        }

        public static Image CreateImage(string name, Transform parent, Color color, Vector2 anchorMin, Vector2 anchorMax, Vector2 offsetMin, Vector2 offsetMax)
        {
            RectTransform rect = CreateRect(name, parent, anchorMin, anchorMax, offsetMin, offsetMax);
            Image image = rect.gameObject.AddComponent<Image>();
            image.color = color;
            image.raycastTarget = false;
            return image;
        }

        public static TextMeshProUGUI CreateText(
            string name,
            Transform parent,
            string value,
            float fontSize,
            Color color,
            TextAlignmentOptions alignment,
            Vector2 anchorMin,
            Vector2 anchorMax,
            Vector2 offsetMin,
            Vector2 offsetMax,
            FontStyles style = FontStyles.Normal)
        {
            RectTransform rect = CreateRect(name, parent, anchorMin, anchorMax, offsetMin, offsetMax);
            TextMeshProUGUI text = rect.gameObject.AddComponent<TextMeshProUGUI>();
            text.text = value;
            text.fontSize = fontSize;
            text.color = color;
            text.alignment = alignment;
            text.fontStyle = style;
            text.enableWordWrapping = false;
            text.overflowMode = TextOverflowModes.Overflow;
            text.raycastTarget = false;

            TMP_FontAsset font = Resources.Load<TMP_FontAsset>("Fonts & Materials/LiberationSans SDF");
            if (font == null)
            {
                font = TMP_Settings.defaultFontAsset;
            }

            if (font != null)
            {
                text.font = font;
            }

            return text;
        }

        public static Button CreateButton(string name, Transform parent, string label, UnityAction onClick, Vector2 anchorMin, Vector2 anchorMax, Vector2 offsetMin, Vector2 offsetMax)
        {
            Image background = CreateImage(name, parent, UiTheme.PanelRaised, anchorMin, anchorMax, offsetMin, offsetMax);
            background.raycastTarget = true;

            Button button = background.gameObject.AddComponent<Button>();
            button.targetGraphic = background;
            button.onClick.AddListener(onClick);

            ColorBlock colors = button.colors;
            colors.normalColor = UiTheme.PanelRaised;
            colors.highlightedColor = UiTheme.WithAlpha(UiTheme.Blue, 0.85f);
            colors.pressedColor = UiTheme.Orange;
            colors.selectedColor = UiTheme.PanelRaised;
            colors.disabledColor = UiTheme.WithAlpha(UiTheme.Muted, 0.3f);
            colors.colorMultiplier = 1f;
            button.colors = colors;

            CreateText(name + " Label", background.transform, label, 22, UiTheme.White, TextAlignmentOptions.Center,
                Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero, FontStyles.Bold);
            return button;
        }
    }
}
