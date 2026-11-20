import preview from '../../.storybook/preview';
import DefaultExample from './examples/Default';
import FailingExample from './examples/Failing';
import LoadMore from './index';

const meta = preview.meta({
    title: 'Components/LoadMore',
    component: LoadMore,
});

export const Default = meta.story({ render: () => <DefaultExample /> });
export const Failing = meta.story({ render: () => <FailingExample /> });
