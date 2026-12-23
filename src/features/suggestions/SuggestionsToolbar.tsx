import { Search } from "lucide-react";

import { SelectField } from "./SelectField";
import type { SortOrder, TypeFilter } from "./suggestionFilters";
import type { SuggestionTab } from "./useSuggestions";

interface SuggestionsToolbarProps {
  tab: SuggestionTab;
  onTabChange: (tab: SuggestionTab) => void;
  counts: { active: number; rejected: number } | null;
  query: string;
  onQueryChange: (query: string) => void;
  type: TypeFilter;
  onTypeChange: (type: TypeFilter) => void;
  sort: SortOrder;
  onSortChange: (sort: SortOrder) => void;
}

const TABS: { value: SuggestionTab; label: string }[] = [
  { value: "active", label: "Activas" },
  { value: "rejected", label: "Rechazadas" },
];

const controlClass =
  "focus-ring h-11 rounded-xl border border-[#232735] bg-[#13151d] text-[#f3f4f8] transition-colors hover:border-[#4a5069]";

export function SuggestionsToolbar({
  tab,
  onTabChange,
  counts,
  query,
  onQueryChange,
  type,
  onTypeChange,
  sort,
  onSortChange,
}: SuggestionsToolbarProps) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <div
        role="group"
        aria-label="Pestañas de solicitudes"
        className="flex gap-1 rounded-xl border border-[#232735] bg-[#13151d] p-1"
      >
        {TABS.map(({ value, label }) => {
          const count = value === "active" ? counts?.active : counts?.rejected;
          return (
            <button
              key={value}
              type="button"
              aria-pressed={tab === value}
              onClick={() => onTabChange(value)}
              className={`focus-ring h-9 rounded-[9px] px-4 text-sm font-semibold transition-colors ${
                tab === value
                  ? "bg-[#f3f4f8] text-[#11131a]"
                  : "text-[#b4bac9] hover:text-[#f3f4f8]"
              }`}
            >
              {label} · {count ?? "–"}
            </button>
          );
        })}
      </div>

      <div className="relative min-w-0 flex-1 basis-[260px]">
        <Search
          aria-hidden
          className="pointer-events-none absolute top-1/2 left-4 h-4 w-4 -translate-y-1/2 text-[#9aa1b4]"
        />
        <input
          type="search"
          aria-label="Buscar solicitudes"
          placeholder="Buscar por correo, # o TMDB"
          value={query}
          onChange={(event) => onQueryChange(event.target.value)}
          className={`${controlClass} w-full pr-4 pl-11 placeholder:text-[#6b7286]`}
        />
      </div>

      <SelectField
        label="Tipo de contenido"
        value={type}
        onChange={(next) => onTypeChange(next as TypeFilter)}
        className="h-11"
      >
        <option value="all">Todas</option>
        <option value="movie">Películas</option>
        <option value="series">Series</option>
      </SelectField>

      <SelectField
        label="Ordenar solicitudes"
        value={sort}
        onChange={(next) => onSortChange(next as SortOrder)}
        className="h-11"
      >
        <option value="recent">Más recientes</option>
        <option value="old">Más antiguas</option>
      </SelectField>
    </div>
  );
}
