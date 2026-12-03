<script lang="ts">
  import { answer, type Ask } from '../api'

  let { id, asks = $bindable() }: { id: string; asks: Ask[] } = $props()

  async function choose(ask: Ask, choice: string) {
    asks = asks.filter((item) => item.key !== ask.key)
    await answer(id, ask.key, choice).catch(() => {})
  }
</script>

{#each asks as ask (ask.key)}
  <section class="glass enter">
    <p class="label">Pedido de permissão</p>
    <p class="title">{ask.title || 'Usar uma ferramenta'}</p>
    <div>
      {#each ask.choices as choice, i (choice.id)}
        <button class:main={choice.allow && i === 0} onclick={() => choose(ask, choice.id)}>{choice.name}</button>
      {/each}
    </div>
  </section>
{/each}

<style>
  section {
    margin-bottom: 10px;
    padding: 14px;
    border-radius: 18px;
  }

  .label {
    margin: 0;
    color: var(--fg-3);
    font-size: 0.75rem;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .title {
    margin: 4px 0 12px;
    color: var(--fg);
    overflow-wrap: anywhere;
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  button {
    padding: 8px 14px;
    border: 1px solid var(--line-2);
    border-radius: 10px;
    background: var(--surface);
    font-size: 0.9rem;
  }

  .main {
    border-color: rgba(255, 255, 255, 0.25);
    background: rgba(255, 255, 255, 0.14);
  }
</style>
