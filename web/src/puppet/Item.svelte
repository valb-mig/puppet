<script lang="ts">
  import type { Puppet } from '../api'
  import { ago } from '../time'
  import Face from './Face.svelte'
  import { nameOf } from './name'

  let { puppet, now }: { puppet: Puppet; now: number } = $props()

  const project = $derived(puppet.cwd.split('/').filter(Boolean).pop() ?? puppet.cwd)
</script>

<li>
  <Face seed={puppet.id} />
  <div class="text">
    <div class="top">
      <strong>{nameOf(puppet.id)}</strong>
      <span class="project">{project}</span>
      <time>{ago(puppet.updated, now)}</time>
    </div>
    <p>{puppet.title || 'Sem título'}</p>
  </div>
</li>

<style>
  li {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid var(--line);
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
