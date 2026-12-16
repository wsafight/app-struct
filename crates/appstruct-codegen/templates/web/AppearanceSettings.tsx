import { Check, Monitor, Moon, Palette, RotateCcw, Sun } from "lucide-react";
import { useState } from "react";
import { DialogFrame } from "./Dialog";
import { readAppearance, saveAppearance, t, type Appearance } from "../ui";

const schemes = [
  ["light", "Light", Sun],
  ["dark", "Dark", Moon],
  ["system", "System", Monitor],
] as const;

export function AppearanceSettings() {
  const [open, setOpen] = useState(false);
  const [settings, setSettings] = useState(readAppearance);
  function change(next: Partial<Appearance>) {
    setSettings(saveAppearance({ ...settings, ...next }));
  }

  return (
    <>
      <button
        type="button"
        className="icon-button"
        title={t("Appearance")}
        aria-label={t("Appearance")}
        onClick={() => setOpen(true)}
      >
        <Palette size={18} />
      </button>
      <DialogFrame
        title={t("Appearance")}
        open={open}
        onCancel={() => setOpen(false)}
      >
        <fieldset className="appearance-options">
          <legend>{t("Color scheme")}</legend>
          {schemes.map(([colorScheme, label, Icon]) => (
            <button
              type="button"
              key={colorScheme}
              aria-pressed={settings.colorScheme === colorScheme}
              onClick={() => change({ colorScheme })}
            >
              <Icon size={16} />
              {t(label)}
            </button>
          ))}
        </fieldset>
        <fieldset className="appearance-options">
          <legend>{t("Accent color")}</legend>
          {(["emerald", "ocean", "plum"] as const).map((palette) => (
            <button
              type="button"
              key={palette}
              aria-pressed={settings.palette === palette}
              onClick={() => change({ palette })}
            >
              <span className="swatch" data-palette={palette}>
                {settings.palette === palette && <Check size={13} />}
              </span>
              {t({ emerald: "Emerald", ocean: "Ocean", plum: "Plum" }[palette])}
            </button>
          ))}
        </fieldset>
        <fieldset className="appearance-options">
          <legend>{t("Table density")}</legend>
          {(["comfortable", "compact"] as const).map((density) => (
            <button
              type="button"
              key={density}
              aria-pressed={settings.density === density}
              onClick={() => change({ density })}
            >
              {t(density === "compact" ? "Compact" : "Comfortable")}
            </button>
          ))}
        </fieldset>
        <div className="dialog-actions">
          <button
            type="button"
            className="secondary-button"
            onClick={() => setSettings(saveAppearance())}
          >
            <RotateCcw size={15} />
            {t("Restore defaults")}
          </button>
          <button
            type="button"
            className="primary-button"
            onClick={() => setOpen(false)}
          >
            {t("Close")}
          </button>
        </div>
      </DialogFrame>
    </>
  );
}
