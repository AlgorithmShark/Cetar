import { Tab } from "../../components/Tab";
import { ToggleRow } from "../../components/ToggleRow";
import { getActiveProfile, useAppStore } from "../../stores/appStore";

export function CategoryTabs() {
  const library = useAppStore((s) => s.library);
  const settings = useAppStore((s) => s.settings);
  const activeCategory = useAppStore((s) => s.activeCategory);
  const setActiveCategory = useAppStore((s) => s.setActiveCategory);
  const updateSettingsPatch = useAppStore((s) => s.updateSettingsPatch);

  const profile = getActiveProfile(library, settings.activeProfileId);
  const profileSounds = profile.soundIds
    .map((id) => library.sounds.find((s) => s.id === id))
    .filter((s): s is NonNullable<typeof s> => Boolean(s));

  const favoriteCount = profileSounds.filter((s) => s.favorite).length;

  const tagCounts = new Map<string, number>();
  for (const sound of profileSounds) {
    for (const tag of sound.tags) {
      tagCounts.set(tag, (tagCounts.get(tag) ?? 0) + 1);
    }
  }
  const topTags = Array.from(tagCounts.entries()).sort((a, b) => b[1] - a[1]);

  return (
    <nav className="category-strip" aria-label="Sound categories">
      <div className="category-tabs" role="tablist">
        <Tab
          label={`All [${profileSounds.length}]`}
          active={activeCategory === "all"}
          onClick={() => {
            setActiveCategory("all");
          }}
        />
        <Tab
          label={`[*] Favorites [${favoriteCount}]`}
          active={activeCategory === "favorites"}
          onClick={() => {
            setActiveCategory("favorites");
          }}
        />
        {topTags.map(([tag, count]) => (
          <Tab
            key={tag}
            label={`#${tag} [${count}]`}
            active={activeCategory === tag}
            onClick={() => {
              setActiveCategory(tag);
            }}
          />
        ))}
      </div>

      <div className="category-tools">
        <ToggleRow
          checked={settings.normalizeByDefault}
          label="Normalize -14 LUFS"
          onChange={(checked) => {
            void updateSettingsPatch({ normalizeByDefault: checked });
          }}
        />
      </div>
    </nav>
  );
}
