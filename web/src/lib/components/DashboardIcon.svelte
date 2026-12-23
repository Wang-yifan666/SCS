<script lang="ts">
	let { name, class: className = 'h-4 w-4' }: { name: string; class?: string } = $props();
</script>

<svg
	class={className}
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width="1.8"
	stroke-linecap="round"
	stroke-linejoin="round"
	aria-hidden="true"
>
	{#if name === 'home'}
		<path d="m3 11 9-8 9 8" />
		<path d="M5 10v10h14V10" />
	{:else if name === 'calendar'}
		<rect x="3" y="5" width="18" height="16" rx="2" />
		<path d="M16 3v4M8 3v4M3 11h18" />
	{:else if name === 'chart'}
		<path d="M4 20V10M10 20V4M16 20v-7M2 20h20" />
	{:else if name === 'target'}
		<circle cx="12" cy="12" r="8.5" />
		<circle cx="12" cy="12" r="4.5" />
		<circle cx="12" cy="12" r="1" fill="currentColor" stroke="none" />
	{:else if name === 'tasks'}
		<rect x="3" y="3" width="18" height="18" rx="4" />
		<path d="m8 12 2.5 2.5L16 9" />
	{:else if name === 'status'}
		<path d="M22 12h-4l-3 8-4-16-3 8H2" />
	{:else if name === 'logout'}
		<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9" />
	{:else if name === 'book'}
		<path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
		<path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z" />
	{:else if name === 'award'}
		<circle cx="12" cy="8" r="5" />
		<path d="m8.5 12-1.5 9 5-3 5 3-1.5-9" />
	{:else if name === 'trending'}
		<path d="m3 17 6-6 4 4 8-8" />
		<path d="M15 7h6v6" />
	{:else if name === 'user'}
		<circle cx="12" cy="8" r="4" />
		<path d="M4 21a8 8 0 0 1 16 0" />
	{/if}
</svg>
