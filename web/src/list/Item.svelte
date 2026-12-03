<script lang="ts">
  import type { Puppet } from '../api'
  import Face from '../puppet/Face.svelte'
  import { nameOf } from '../puppet/name'
  import { ago } from '../time'

  let { puppet, now }: { puppet: Puppet; now: number } = $props()

  const project = $derived(puppet.cwd.split('/').filter(Boolean).pop() ?? puppet.cwd)
</script>

<li>
  <a href="#/{puppet.id}">
    <Face seed={puppet.id} />
    <div class="text">
      <div class="top">
        <strong>{nameOf(puppet.id)}</strong>
        {#if puppet.state !== 'stopped'}<i class={puppet.state} title={puppet.state === 'busy' ? 'Trabalhando' : 'Aberta'}></i>{/if}
        <span class="project">{project}</span>
        <time>{ago(puppet.updated, now)}</time>
      </div>
      <p>{puppet.title || 'Sem título'}</p>
    </div>
  </a>
</li>

<style>
  li {
    border-bottom: 1px solid var(--line);
  }

  a {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 12px 16px;
    color: inherit;
    text-decoration: none;
  }

  a:active {
    background: var(--line);
  }

  .text {
    min-width: 0;
    flex: 1;
  }

  .top {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }

  i {
    width: 7px;
    height: 7px;
    flex-shrink: 0;
    align-self: center;
    border-radius: 50%;
    background: #2fc677;
  }

  .busy {
    background: #f5a524;
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.3;
    }
  }

  .project {
    color: var(--dim);
    font-size: 0.85em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  time {
    margin-left: auto;
    color: var(--dim);
    font-size: 0.8em;
    white-space: nowrap;
  }

  p {
    margin: 2px 0 0;
    color: var(--dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
