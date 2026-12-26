/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: neda-sil <neda-sil@student.42.fr>          +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/26 19:10:50 by neda-sil          #+#    #+#             */
/*   Updated: 2026/12/26 22:20:41 by neda-sil         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

/*
	A prime number is a number that can only be divisible by 1 and himself.
	In a first place, if it's an even number, it's divisible by 2, so we can exclude that case,
	the only even prime number is 2, that's why we check that case too.
	0 and 1 not being prime numbers, we can check that in the same condition.

	In this loop, we're asking to check every numbers between 3 and the square root of n,
	but checking every 2 numbers:
	"isqurt()" is a method of integers numbers that returns an integer square root
	"step_by(2)" means that we want to check every 2 numbers, so "3, 5, 7..."
		because we know that even numbers can't be prime
*/

pub fn ft_is_prime(n: u64) -> bool
{
	if (n % 2 == 0 && n != 2) || n < 2
	{
		return false;
	}
	for i in (3..=n.isqrt()).step_by(2)
	{
		if n % i == 0
		{
			return false;
		}
	}
	return true;
}
