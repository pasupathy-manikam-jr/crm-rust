import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\QuoteApprovalController::__invoke
* @see app/Http/Controllers/QuoteApprovalController.php:19
* @route '/quotes/{quote}/approval'
*/
const QuoteApprovalController = (args: { quote: number | { id: number } } | [quote: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: QuoteApprovalController.url(args, options),
    method: 'post',
})

QuoteApprovalController.definition = {
    methods: ["post"],
    url: '/quotes/{quote}/approval',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\QuoteApprovalController::__invoke
* @see app/Http/Controllers/QuoteApprovalController.php:19
* @route '/quotes/{quote}/approval'
*/
QuoteApprovalController.url = (args: { quote: number | { id: number } } | [quote: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { quote: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { quote: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            quote: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        quote: typeof args.quote === 'object'
        ? args.quote.id
        : args.quote,
    }

    return QuoteApprovalController.definition.url
            .replace('{quote}', parsedArgs.quote.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\QuoteApprovalController::__invoke
* @see app/Http/Controllers/QuoteApprovalController.php:19
* @route '/quotes/{quote}/approval'
*/
QuoteApprovalController.post = (args: { quote: number | { id: number } } | [quote: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: QuoteApprovalController.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\QuoteApprovalController::__invoke
* @see app/Http/Controllers/QuoteApprovalController.php:19
* @route '/quotes/{quote}/approval'
*/
const QuoteApprovalControllerForm = (args: { quote: number | { id: number } } | [quote: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: QuoteApprovalController.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\QuoteApprovalController::__invoke
* @see app/Http/Controllers/QuoteApprovalController.php:19
* @route '/quotes/{quote}/approval'
*/
QuoteApprovalControllerForm.post = (args: { quote: number | { id: number } } | [quote: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: QuoteApprovalController.url(args, options),
    method: 'post',
})

QuoteApprovalController.form = QuoteApprovalControllerForm

export default QuoteApprovalController