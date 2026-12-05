% EXAMPLE Typical calls of ricemath.uncertain and one error in the two-output form.
% Copyright (c) 2026 Kevin J. Rice
a = ricemath.uncertain.new(10, 0.3);
b = ricemath.uncertain.new(4, 0.4);
total = ricemath.uncertain.add(a, b);
product = ricemath.uncertain.mul(a, b);
root = ricemath.uncertain.sqrt(a);
handles = [total, product, root];
labels = {'add', 'mul', 'sqrt'};
for k = 1:numel(handles)
    nominal = ricemath.uncertain.nominal(handles(k));
    spread = ricemath.uncertain.std_dev(handles(k));
    fprintf('%s: %.12g +- %.12g\n', labels{k}, nominal, spread);
end
slope = ricemath.uncertain.derivative(product, a);
fprintf('derivative of mul by a: %.12g\n', slope);
[~, err] = ricemath.uncertain.new(1, -1);
fprintf('error: %d %s\n', err.status, err.kind_name);
fprintf('message: %s\n', err.message);
ricemath.uncertain.free([a, b, total, product, root]);
