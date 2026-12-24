import { describe, expect, it } from 'vitest';
import type { Term } from '../api/admin';
import { currentTermFor, orderTermsForSelect } from './terms';

const terms: Term[] = [
	{
		tid: 'S1',
		starts: '2026-05-28',
		ends: '2026-09-25',
		opens: '2026-05-18T00:00:00',
		closes: '2026-06-07T00:00:00'
	},
	{
		tid: 'S2',
		starts: '2026-11-24',
		ends: '2027-03-24',
		opens: '2026-11-14T00:00:00',
		closes: '2027-02-22T00:00:00'
	}
];

describe('currentTermFor', () => {
	it('selects the term containing today', () => {
		expect(currentTermFor(terms, new Date(2026, 11, 24))?.tid).toBe('S2');
		expect(currentTermFor(terms, new Date(2026, 6, 1))?.tid).toBe('S1');
	});

	it('returns null when no term contains today', () => {
		expect(currentTermFor(terms, new Date(2026, 9, 1))).toBeNull();
	});

	it('prefers the latest term start when multiple terms overlap', () => {
		const overlapping: Term[] = [
			{ ...terms[0] },
			{ ...terms[1], starts: '2026-08-01', ends: '2027-03-24' }
		];
		expect(currentTermFor(overlapping, new Date(2026, 11, 24))?.tid).toBe('S2');
	});
});

describe('orderTermsForSelect', () => {
	it('puts the current term first and newer terms before older ones', () => {
		expect(orderTermsForSelect(terms, 'S2').map((term) => term.tid)).toEqual(['S2', 'S1']);
		expect(orderTermsForSelect(terms, 'S1').map((term) => term.tid)).toEqual(['S1', 'S2']);
		expect(orderTermsForSelect(terms, null).map((term) => term.tid)).toEqual(['S2', 'S1']);
	});
});
