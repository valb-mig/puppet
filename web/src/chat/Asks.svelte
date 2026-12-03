<script lang="ts">
  import { answer, type Ask } from '../api'

  let { id, asks = $bindable() }: { id: string; asks: Ask[] } = $props()

  async function choose(ask: Ask, choice: string) {
    asks = asks.filter((item) => item.key !== ask.key)
    await answer(id, ask.key, choice).catch(() => {})
  }
</script>

{#each asks as ask (ask.key)}
  <section>
    <p>Posso usar <b>{ask.title || 'uma ferramenta'}</b>?</p>
    <div>
      {#each ask.choices as choice (choice.id)}
        <button class:allow={choice.allow} onclick={() => choose(ask, choice.id)}>{choice.name}</button>
      {/each}
    </div>
  </section>
{/each}

<style>
  section {
    margin-bottom: 8px;
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--bg);
  }

  p {
    margin: 0 0 10px;
    overflow-wrap: anywhere;
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  button {
    padding: 8px 12px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: none;
    color: inherit;
    font: inherit;
  }

  .allow:first-child {
    border-color: var(--fg);
    background: var(--fg);
    color: var(--bg);
  }
</style>
