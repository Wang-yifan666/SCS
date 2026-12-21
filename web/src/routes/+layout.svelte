<script lang="ts">
	import './layout.css';
	import type { LayoutProps } from './$types';
	import BlendCursor from '../lib/components/BlendCursor.svelte';

	let { children }: LayoutProps = $props();
</script>

{@render children()}

<!-- Keep the cursor at the root: an ancestor with isolation or transform would trap its blend mode. -->
<BlendCursor />
