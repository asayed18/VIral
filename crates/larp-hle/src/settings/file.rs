//! The settings file: an ini of `key = value` lines under `[section]`
//! headers, with `;` or `#` comments. Kept as its lines, so that a value
//! changed from the menu replaces its one line and every comment stays.

use larp_game::settings::{Page, SETTINGS, Setting, When};

pub(super) struct File {
    lines: Vec<String>,
}

/// One `key = value` line: its number (from 1), the key and the value,
/// trimmed, without an inline comment.
pub(super) struct Entry<'a> {
    pub(super) line: usize,
    pub(super) key: &'a str,
    pub(super) value: &'a str,
}

/// A line's key and value, if it is a `key = value` line.
fn entry(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with([';', '#', '[']) {
        return None;
    }
    let (key, value) = t.split_once('=')?;
    let value = value.split([';', '#']).next().unwrap_or("");
    Some((key.trim(), value.trim()))
}

/// The section a page's options are in.
pub(super) fn section(page: Page) -> &'static str {
    match page {
        Page::Picture => "picture",
        Page::Untested => "untested",
    }
}

impl File {
    pub(super) fn parse(text: &str) -> File {
        File {
            lines: text.lines().map(str::to_owned).collect(),
        }
    }

    /// Lines that are not entries, comments, blank or a section header.
    pub(super) fn strays(&self) -> impl Iterator<Item = usize> + '_ {
        self.lines.iter().enumerate().filter_map(|(i, l)| {
            let t = l.trim();
            let plain = t.is_empty()
                || t.starts_with([';', '#'])
                || (t.starts_with('[') && t.ends_with(']'));
            (!plain && entry(l).is_none()).then_some(i + 1)
        })
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
        self.lines.iter().enumerate().filter_map(|(i, l)| {
            entry(l).map(|(key, value)| Entry {
                line: i + 1,
                key,
                value,
            })
        })
    }

    /// `key = value` in place of the key's last line; a key the file does
    /// not have goes at the end of its section, a section it does not have
    /// at the end of the file.
    pub(super) fn set(&mut self, key: &str, value: &str, page: Page) {
        let line = format!("{key} = {value}");
        if let Some(i) = self
            .lines
            .iter()
            .rposition(|l| entry(l).is_some_and(|(k, _)| k == key))
        {
            self.lines[i] = line;
            return;
        }
        let header = format!("[{}]", section(page));
        match self.lines.iter().position(|l| l.trim() == header) {
            Some(start) => {
                // After the section's last entry, or its header.
                let end = self.lines[start + 1..]
                    .iter()
                    .position(|l| l.trim().starts_with('['))
                    .map_or(self.lines.len(), |n| start + 1 + n);
                let after = (start + 1..end)
                    .rev()
                    .find(|&i| entry(&self.lines[i]).is_some())
                    .unwrap_or(start);
                self.lines.insert(after + 1, line);
            }
            None => {
                self.lines.push(String::new());
                self.lines.push(header);
                self.lines.push(line);
            }
        }
    }

    pub(super) fn text(&self) -> String {
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }
}

/// The values an option takes, for its comment and for a warning.
pub(super) fn values(setting: &Setting) -> String {
    let numbers: Vec<Option<i64>> = setting
        .choices
        .iter()
        .map(|c| c.text.parse::<i64>().ok().filter(|&n| n as f64 == c.value))
        .collect();
    let consecutive = numbers.len() > 4
        && numbers.iter().all(Option::is_some)
        && numbers
            .windows(2)
            .all(|w| w[1].unwrap() == w[0].unwrap() + 1);
    if consecutive {
        return format!(
            "default, {} to {}",
            setting.choices[0].text,
            setting.choices[setting.choices.len() - 1].text
        );
    }
    let mut out = String::from("default");
    for c in setting.choices {
        out.push_str(", ");
        out.push_str(c.text);
    }
    out
}

/// When a change takes effect, as the file's comments say it (always English).
pub(super) fn when(when: When) -> String {
    match when {
        When::Now => "Takes effect at once.".into(),
        When::Reset => "Takes effect at once: the title makes its renderer's resources again.".into(),
        When::Start(why) => format!("Takes effect at the next start ({why})."),
    }
}

/// Localised version of [`when`] for the F10 overlay menu.
pub(super) fn when_localized(when: When) -> String {
    match when {
        When::Now => larp_core::i18n::text("menu.effect.now").to_owned(),
        When::Reset => larp_core::i18n::text("menu.effect.reset").to_owned(),
        When::Start(why) => larp_core::i18n::format("menu.effect.start", &[&localize_start_reason(why)]),
    }
}

fn localize_start_reason(why: &str) -> &str {
    let key = match why {
        "the title makes its window and back buffers at this size once, at start" => "setting.start_reason.resolution",
        "no hook of the condition of the settings manager's update" => "setting.start_reason.no_update_hook",
        "neither DLSS nor FSR is there, or no hook of the title's frame reset" => "setting.start_reason.no_upscaler_or_reset",
        _ => return why,
    };
    larp_core::i18n::text(key)
}

/// The baseline a first-run file writes instead of `default` for one key:
/// the output size and upscaler mode this layer is tuned for, plus low
/// values for the expensive fixed-cost passes (volumetrics, global
/// illumination, reflections, directional/local shadows, water,
/// particles, RT shadows, SSRO samples) and short LOD distances
/// (`grass_lod`, `lod_scale`). Those fixed-cost passes dominate frame
/// time at city density and do not scale with render resolution; LOD
/// distances cut draw counts. Only a file written because there was
/// none gets these; an existing file's values are never rewritten by
/// defaults, and users can raise any of them in F10/the file afterwards.
/// (`upscaler_mode`'s layer default already is `performance`; written
/// out, the baseline is in the file in so many words. `resolution`
/// would otherwise leave the title's saved size.)
fn first_run_baseline(key: &str) -> Option<&'static str> {
    match key {
        "resolution" => Some("1920x1080"),
        "upscaler_mode" => Some("performance"),
        "volumetrics_quality" => Some("low"),
        "global_illumination_quality" => Some("low"),
        "reflection_quality" => Some("low"),
        "directional_shadow_quality" => Some("low"),
        "local_shadow_quality" => Some("low"),
        "water_quality" => Some("low"),
        "particle_quality" => Some("low"),
        "grass_lod" => Some("0.25"),
        "lod_scale" => Some("0.5"),
        "ssro_sample_count" => Some("1"),
        "rt_directional_shadows" => Some("low"),
        "rt_local_shadows" => Some("low"),
        _ => None,
    }
}

/// The file as it is written when there is none: every option at its
/// default, which leaves the title's own values, except the first-run
/// baselines ([`first_run_baseline`]).
pub(super) fn default_text() -> String {
    let mut out = String::from(
        "; The compatibility layer's settings for this title: the title's graphics settings, which the
; console build has no menu for, and the layer's own options.
;
; `default` leaves the title's own value (the layer's, for one of the layer's options). A first run
; instead writes baselines: `resolution` 1920x1080, `upscaler_mode` performance, the fixed-cost
; volumetrics / global illumination / reflection / directional and local shadow / water / particle /
; RT shadow quality keys at low, `grass_lod` at 0.25, `lod_scale` at 0.5 and `ssro_sample_count` at 1.
; Every other key stays at default. Change any of them freely; an existing file is never rewritten by
; defaults. The menu over the game (F10) shows the same options and writes
; each change here at once, keeping these comments. An environment variable that sets the same thing
; (each option's comment names it) wins over this file. Unknown keys and values not listed are
; reported in the log and ignored.
",
    );
    for page in [Page::Picture, Page::Untested] {
        out.push('\n');
        match page {
            Page::Picture => out.push_str("; Settings whose effect was read in the title's code.\n"),
            Page::Untested => out.push_str(
                "; Untested: settings the title reads whose effect on this host is not known. Quality levels:\n\
                 ; low, medium, high, ultra.\n",
            ),
        }
        out.push_str(&format!("[{}]\n", section(page)));
        for s in SETTINGS.iter().filter(|s| s.page == page) {
            out.push('\n');
            out.push_str(&format!("; {}. {}\n", s.label, s.about));
            let mut tail = format!("Values: {}. {}", values(s), when(s.when));
            if let Some(var) = s.env {
                tail.push_str(&format!(" {var} wins over it."));
            }
            out.push_str(&format!("; {tail}\n"));
            out.push_str(&format!("{} = {}\n", s.key, first_run_baseline(s.key).unwrap_or("default")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_file_has_perf_preset_baselines_and_nothing_else_set() {
        // The full first-run baseline set: resolution/upscaler plus the
        // fixed-cost passes at low and short LOD distances.
        const BASELINES: &[(&str, &str)] = &[
            ("resolution", "1920x1080"),
            ("upscaler_mode", "performance"),
            ("volumetrics_quality", "low"),
            ("global_illumination_quality", "low"),
            ("reflection_quality", "low"),
            ("directional_shadow_quality", "low"),
            ("local_shadow_quality", "low"),
            ("water_quality", "low"),
            ("particle_quality", "low"),
            ("grass_lod", "0.25"),
            ("lod_scale", "0.5"),
            ("ssro_sample_count", "1"),
            ("rt_directional_shadows", "low"),
            ("rt_local_shadows", "low"),
        ];
        let text = default_text();
        for &(key, want) in BASELINES {
            assert!(
                text.contains(&format!("{key} = {want}\n")),
                "{key} baseline {want}:\n{text}"
            );
            assert!(
                !text.contains(&format!("{key} = default")),
                "{key} not at default:\n{text}"
            );
            assert_eq!(first_run_baseline(key), Some(want), "{key} baseline");
        }
        for s in SETTINGS {
            if let Some(want) = first_run_baseline(s.key) {
                // The baseline must be a value the option actually takes,
                // and must be one of the expected perf-preset baselines.
                assert!(
                    BASELINES.contains(&(s.key, want)),
                    "{} = {want} is an unexpected baseline",
                    s.key
                );
                assert!(
                    s.choices.iter().any(|c| c.text == want),
                    "{} = {want} is not one of its choices",
                    s.key
                );
            } else {
                assert!(
                    text.contains(&format!("{} = default\n", s.key)),
                    "{} stays at default",
                    s.key
                );
            }
        }
        // Every expected baseline key exists in SETTINGS.
        for &(key, _) in BASELINES {
            assert!(SETTINGS.iter().any(|s| s.key == key), "{key} in SETTINGS");
        }
    }
}
