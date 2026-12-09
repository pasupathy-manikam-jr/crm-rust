import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\ConvertLeadController::__invoke
* @see app/Http/Controllers/ConvertLeadController.php:17
* @route '/leads/{lead}/convert'
*/
const ConvertLeadController = (args: { lead: number | { id: number } } | [lead: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: ConvertLeadController.url(args, options),
    method: 'post',
})

ConvertLeadController.definition = {
    methods: ["post"],
    url: '/leads/{lead}/convert',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\ConvertLeadController::__invoke
* @see app/Http/Controllers/ConvertLeadController.php:17
* @route '/leads/{lead}/convert'
*/
ConvertLeadController.url = (args: { lead: number | { id: number } } | [lead: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { lead: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { lead: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            lead: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        lead: typeof args.lead === 'object'
        ? args.lead.id
        : args.lead,
    }

    return ConvertLeadController.definition.url
            .replace('{lead}', parsedArgs.lead.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\ConvertLeadController::__invoke
* @see app/Http/Controllers/ConvertLeadController.php:17
* @route '/leads/{lead}/convert'
*/
ConvertLeadController.post = (args: { lead: number | { id: number } } | [lead: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: ConvertLeadController.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\ConvertLeadController::__invoke
* @see app/Http/Controllers/ConvertLeadController.php:17
* @route '/leads/{lead}/convert'
*/
const ConvertLeadControllerForm = (args: { lead: number | { id: number } } | [lead: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: ConvertLeadController.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\ConvertLeadController::__invoke
* @see app/Http/Controllers/ConvertLeadController.php:17
* @route '/leads/{lead}/convert'
*/
ConvertLeadControllerForm.post = (args: { lead: number | { id: number } } | [lead: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: ConvertLeadController.url(args, options),
    method: 'post',
})

ConvertLeadController.form = ConvertLeadControllerForm

export default ConvertLeadController