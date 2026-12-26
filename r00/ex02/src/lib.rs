/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: neda-sil <neda-sil@student.42.fr>          +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/25 18:17:47 by neda-sil          #+#    #+#             */
/*   Updated: 2026/12/26 18:58:52 by neda-sil         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

/*
	An absolute value is a value that canno't be < 0, si if x < 0, then return -x, else x

	A prototype as been given, here is what it means:
		- "pub": function is is public, so we can use it outside of the current module,
				 functions are private by default
		- "fn": define a fonction
		- "ft_abs": function name
		- "n:": var name with it type writen next
		- "i32": 32bits signed integer
		- "->": define a return value
		- "u32": 32 bites unsigned integer

		"as" is the keyword to cast, casts the var or the value to the asked type
*/

pub fn	ft_abs(n: i32) -> u32
{
	if n == -2147483648
	{
		return 2147483648;
	}
	if n < 0
	{
		return (n * -1) as u32;
	}
	return n as u32;
}
