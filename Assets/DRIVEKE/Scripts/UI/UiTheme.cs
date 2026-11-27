using UnityEngine;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Single source of truth for the DRIVE KE restrained charcoal/white/orange/blue UI language.
    /// </summary>
    public static class UiTheme
    {
        public static readonly Color Charcoal = Hex("0B0E11");
        public static readonly Color Panel = Hex("151A20");
        public static readonly Color PanelRaised = Hex("1D242C");
        public static readonly Color White = Hex("F5F7FA");
        public static readonly Color Orange = Hex("FF6B18");
        public static readonly Color Blue = Hex("22C1F2");
        public static readonly Color Muted = Hex("8A94A6");
        public static readonly Color Danger = Hex("E5484D");

        public static Color Hex(string hex)
        {
            ColorUtility.TryParseHtmlString("#" + hex, out Color color);
            return color;
        }

        public static Color WithAlpha(Color color, float alpha)
        {
            color.a = Mathf.Clamp01(alpha);
            return color;
        }
    }
}
