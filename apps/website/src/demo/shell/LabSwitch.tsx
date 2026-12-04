import { For } from "solid-js"
import { LABS, type LabId } from "../labs"

interface LabSwitchProps {
  active: LabId
  onSelect: (id: LabId) => void
}

const ariaBool = (value: boolean): "true" | "false" => (value ? "true" : "false")

export function LabSwitch(props: LabSwitchProps) {
  return (
    <div class="lab-switch" role="tablist" aria-label="Engine labs">
      <For each={LABS}>
        {(lab) => (
          <button
            type="button"
            role="tab"
            aria-selected={ariaBool(lab.id === props.active)}
            onClick={() => props.onSelect(lab.id)}
          >
            {lab.title}
          </button>
        )}
      </For>
    </div>
  )
}
