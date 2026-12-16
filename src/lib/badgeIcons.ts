import {
  Award,
  Calendar,
  CalendarCheck,
  CalendarDays,
  CalendarRange,
  Clock,
  Compass,
  Crown,
  Flame,
  Gamepad2,
  Gem,
  Hourglass,
  Medal,
  Moon,
  Package,
  Puzzle,
  Rocket,
  Shield,
  Swords,
  Timer,
  Trophy,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";

const icons: Record<string, LucideIcon> = {
  rocket: Rocket,
  clock: Clock,
  timer: Timer,
  flame: Flame,
  calendar: Calendar,
  medal: Medal,
  trophy: Trophy,
  crown: Crown,
  gamepad: Gamepad2,
  swords: Swords,
  shield: Shield,
  "calendar-check": CalendarCheck,
  "calendar-days": CalendarDays,
  "calendar-range": CalendarRange,
  gem: Gem,
  hourglass: Hourglass,
  puzzle: Puzzle,
  package: Package,
  compass: Compass,
  moon: Moon,
};

export function badgeIcon(name: string): LucideIcon {
  return icons[name] ?? Award;
}
