import type { PresetConfigOverrides } from "../types";
import type { MechanicKey } from "./mechanicDescriptions";
import rawTagCatalog from "./experimentTags.json";

export interface ExperimentTagSpec {
  id: string;
  label: string;
  desc: string;
  autoOn?: MechanicKey[];
  autoOff?: MechanicKey[];
  lockOff?: MechanicKey[];
}

export interface BoundaryPairSpec {
  id: string;
  left: ExperimentTagSpec;
  right: ExperimentTagSpec;
}

export interface MechanicsConfigLike {
  intuitiveFastReply?: boolean;
  allowPassTurn?: boolean;
  randomMoodDice?: boolean;
  enablePrivateNotes?: boolean;
  enableBoardTools?: boolean;
  enableSmartSelector?: boolean;
}

export const MAIN_TONE_TAGS: ExperimentTagSpec[] =
  rawTagCatalog.mainTones as ExperimentTagSpec[];

export const BOUNDARY_TAG_PAIRS: BoundaryPairSpec[] =
  rawTagCatalog.boundaryPairs as BoundaryPairSpec[];

const ALL_TAG_MAP = new Map<string, ExperimentTagSpec>();
for (const t of MAIN_TONE_TAGS) {
  ALL_TAG_MAP.set(t.id, t);
}
for (const p of BOUNDARY_TAG_PAIRS) {
  ALL_TAG_MAP.set(p.left.id, p.left);
  ALL_TAG_MAP.set(p.right.id, p.right);
}

export function getTagSpec(tagId: string): ExperimentTagSpec | undefined {
  return ALL_TAG_MAP.get(tagId);
}

export function extractMechanicsFromConfig(
  cfg: MechanicsConfigLike
): Record<MechanicKey, boolean> {
  return {
    intuitiveFastReply: Boolean(cfg.intuitiveFastReply),
    allowPassTurn: Boolean(cfg.allowPassTurn),
    randomMoodDice: Boolean(cfg.randomMoodDice),
    enablePrivateNotes: Boolean(cfg.enablePrivateNotes),
    enableBoardTools: cfg.enableBoardTools ?? true,
    enableSmartSelector: cfg.enableSmartSelector ?? true,
  };
}

export function assignMechanicsToConfig(
  target: MechanicsConfigLike,
  mechanics: Record<MechanicKey, boolean>
): void {
  target.intuitiveFastReply = mechanics.intuitiveFastReply;
  target.allowPassTurn = mechanics.allowPassTurn;
  target.randomMoodDice = mechanics.randomMoodDice;
  target.enablePrivateNotes = mechanics.enablePrivateNotes;
  target.enableBoardTools = mechanics.enableBoardTools;
  target.enableSmartSelector = mechanics.enableSmartSelector;
}

export function mechanicsToPresetOverrides(
  mechanics: Record<MechanicKey, boolean>
): PresetConfigOverrides {
  return {
    allowPassTurn: mechanics.allowPassTurn,
    randomMoodDice: mechanics.randomMoodDice,
    intuitiveFastReply: mechanics.intuitiveFastReply,
    enableWhiteboard: mechanics.enableBoardTools,
    enablePrivateNotes: mechanics.enablePrivateNotes,
    smartTurnOrder: mechanics.enableSmartSelector,
  };
}

export function presetOverridesToMechanics(
  rec?: PresetConfigOverrides | null,
  fallback?: Record<MechanicKey, boolean>
): Record<MechanicKey, boolean> {
  return {
    intuitiveFastReply: rec?.intuitiveFastReply ?? fallback?.intuitiveFastReply ?? false,
    allowPassTurn: rec?.allowPassTurn ?? fallback?.allowPassTurn ?? false,
    randomMoodDice: rec?.randomMoodDice ?? fallback?.randomMoodDice ?? false,
    enablePrivateNotes: rec?.enablePrivateNotes ?? fallback?.enablePrivateNotes ?? false,
    enableBoardTools: rec?.enableWhiteboard ?? fallback?.enableBoardTools ?? true,
    enableSmartSelector: rec?.smartTurnOrder ?? fallback?.enableSmartSelector ?? true,
  };
}

/** Returns a map of MechanicKey -> locking tag label (or null if unlocked). */
export function getLockedMechanics(tags: string[]): Record<MechanicKey, string | null> {
  const locked: Record<MechanicKey, string | null> = {
    intuitiveFastReply: null,
    allowPassTurn: null,
    randomMoodDice: null,
    enablePrivateNotes: null,
    enableBoardTools: null,
    enableSmartSelector: null,
  };
  for (const tagId of tags) {
    const spec = ALL_TAG_MAP.get(tagId);
    if (!spec?.lockOff) continue;
    for (const key of spec.lockOff) {
      if (!locked[key]) {
        locked[key] = spec.label;
      }
    }
  }
  return locked;
}

/** Applies tag lock-offs onto a mechanics state object without altering unlocked toggles. */
export function applyTagLocksToMechanics(
  tags: string[],
  mechanics: Record<MechanicKey, boolean>
): Record<MechanicKey, boolean> {
  const locked = getLockedMechanics(tags);
  const next = { ...mechanics };
  (Object.keys(locked) as MechanicKey[]).forEach((k) => {
    if (locked[k]) {
      next[k] = false;
    }
  });
  return next;
}

/**
 * Toggles a tag (respecting Row 1 single-select mutual exclusion & Row 2 pairwise mutual exclusion),
 * then applies newly selected tag's autoOn/autoOff rules and enforces all active lockOff constraints.
 */
export function toggleExperimentTag(
  currentTags: string[],
  targetTagId: string,
  currentMechanics: Record<MechanicKey, boolean>
): { tags: string[]; mechanics: Record<MechanicKey, boolean> } {
  const isAlreadySelected = currentTags.includes(targetTagId);
  let nextTags: string[];

  if (isAlreadySelected) {
    nextTags = currentTags.filter((t) => t !== targetTagId);
    return {
      tags: nextTags,
      mechanics: applyTagLocksToMechanics(nextTags, currentMechanics),
    };
  }

  // Remove mutually exclusive peers
  const isMain = MAIN_TONE_TAGS.some((t) => t.id === targetTagId);
  if (isMain) {
    const mainIds = new Set(MAIN_TONE_TAGS.map((t) => t.id));
    nextTags = currentTags.filter((t) => !mainIds.has(t));
  } else {
    const pair = BOUNDARY_TAG_PAIRS.find(
      (p) => p.left.id === targetTagId || p.right.id === targetTagId
    );
    if (pair) {
      nextTags = currentTags.filter((t) => t !== pair.left.id && t !== pair.right.id);
    } else {
      nextTags = [...currentTags];
    }
  }
  nextTags.push(targetTagId);

  const nextMechanics = { ...currentMechanics };
  const spec = ALL_TAG_MAP.get(targetTagId);
  if (spec?.autoOn) {
    for (const k of spec.autoOn) {
      nextMechanics[k] = true;
    }
  }
  if (spec?.autoOff) {
    for (const k of spec.autoOff) {
      nextMechanics[k] = false;
    }
  }

  return {
    tags: nextTags,
    mechanics: applyTagLocksToMechanics(nextTags, nextMechanics),
  };
}
