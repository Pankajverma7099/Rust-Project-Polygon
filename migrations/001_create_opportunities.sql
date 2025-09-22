CREATE TABLE IF NOT EXISTS opportunities (
    id UUID PRIMARY KEY,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    base_token TEXT NOT NULL,
    quote_token TEXT NOT NULL,
    trade_size_base NUMERIC NOT NULL,
    dex_buy TEXT NOT NULL,
    dex_sell TEXT NOT NULL,
    buy_amount_quote NUMERIC NOT NULL,
    sell_amount_quote NUMERIC NOT NULL,
    simulated_gross_profit NUMERIC NOT NULL,
    simulated_gas_cost NUMERIC NOT NULL,
    simulated_net_profit NUMERIC NOT NULL,
    block_number BIGINT,
    raw_response JSONB
);
